use std::env;
use std::net::IpAddr;
use std::net::SocketAddr;
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use clap::Parser;
use tokio::net::TcpListener;
use tokio::runtime::Builder;

use tokio::signal;
use wharf_accounts::{AccountStore, AppStore, ShareStore};
use wharf_s3::AwsFiles;

use crate::{
    AddressRule, AppBoard, BucketBoard, CommandLine, ConfigFile, DriveCatalog, MachineDrives,
    MachineKey, MachineLogin, MirrorHost, NetworkFolders, PeopleBoard, S3App, ServerConfig,
    ServerError, ServerOptions, ServerState, StopSignal, VolumeSource, WebApp,
};

#[cfg(unix)]
type Termination = Option<tokio::signal::unix::Signal>;
#[cfg(not(unix))]
type Termination = Option<std::convert::Infallible>;

pub struct ServerProgram;

impl ServerProgram {
    const CONTAINER_VARIABLE: &'static str = "WHARF_IN_CONTAINER";
    const ACCOUNTS: &'static str = "accounts.json";
    const SHARES: &'static str = "shares.json";
    const APPS: &'static str = "apps.json";
    const BUCKET_REFRESH: Duration = Duration::from_secs(60);
    const LONGEST_STOP: Duration = Duration::from_secs(5);

    pub fn run() -> ExitCode {
        let line = CommandLine::parse();
        Self::exit_code(Self::start(line))
    }

    pub fn serve(line: CommandLine, stop: StopSignal) -> Result<(), ServerError> {
        let config_path = line.config.clone().unwrap_or_else(ConfigFile::usual_path);
        let config = ConfigFile::load(&config_path)?;
        let options = ServerOptions::chosen(line, &config, config_path.clone());
        Self::check_address(options.listen.ip())?;
        Self::check_address(options.s3_listen.ip())?;
        let aws = AwsFiles::usual();
        let buckets = BucketBoard::new(
            Some(config_path.clone()),
            config.connected_buckets.clone(),
            aws.clone(),
        );
        let people = Self::open_people(&config_path)?;
        let apps = AppBoard::new(Self::open_apps(&config_path)?, options.s3_listen);
        Self::check_one_use(&config, &apps)?;
        let machine_key = Self::open_machine_key(&config_path)?;
        Self::name_closed_folders(&config);
        let catalog = DriveCatalog::new(config, NetworkFolders::system())
            .with_machine(MachineDrives::system())
            .with_file(config_path.clone())
            .with_people(people);
        let state = ServerState::new(catalog, VolumeSource::system())
            .with_buckets(buckets)
            .with_apps(apps)
            .with_machine_key(machine_key)
            .with_machine_login(MachineLogin::system(Self::in_container()));
        let slot = state.mirror_slot();
        std::thread::spawn(move || Self::open_mirrors(&config_path, aws, &slot));
        let runtime = Builder::new_multi_thread().enable_all().build()?;
        runtime.block_on(Self::serve_web(options, state, stop))
    }

    fn check_one_use(config: &ServerConfig, apps: &AppBoard) -> Result<(), ServerError> {
        let mixed = config
            .people
            .drives
            .iter()
            .find_map(|drive| apps.group_on(drive).map(|group| (drive.clone(), group)));
        mixed.map_or(Ok(()), |(drive, group)| {
            Err(ServerError::MixedDrive { drive, group })
        })
    }

    fn name_closed_folders(config: &ServerConfig) {
        let drives = config.shared_drives.iter().map(|drive| &drive.path);
        let folders = NetworkFolders::system();
        drives
            .filter(|path| folders.check(path).is_err())
            .for_each(|path| {
                eprintln!(
                    "wharf-server: {} is not on a network drive that is connected now, so it stays closed",
                    path.display()
                );
            });
    }

    fn open_people(config_path: &Path) -> Result<PeopleBoard, ServerError> {
        let path = config_path.with_file_name(Self::ACCOUNTS);
        let accounts = AccountStore::open(path.clone())
            .map_err(|source| ServerError::ConfigRead { path, source })?;
        let path = config_path.with_file_name(Self::SHARES);
        let shares = ShareStore::open(path.clone())
            .map_err(|source| ServerError::ConfigRead { path, source })?;
        Ok(PeopleBoard::new(accounts, shares))
    }

    fn open_apps(config_path: &Path) -> Result<AppStore, ServerError> {
        let path = config_path.with_file_name(Self::APPS);
        AppStore::open(path.clone()).map_err(|source| ServerError::ConfigRead { path, source })
    }

    fn open_machine_key(config_path: &Path) -> Result<MachineKey, ServerError> {
        let path = config_path.with_file_name(MachineKey::FILE);
        MachineKey::open(config_path).map_err(|source| ServerError::ConfigRead { path, source })
    }

    fn in_container() -> bool {
        env::var_os(Self::CONTAINER_VARIABLE).is_some()
    }

    fn check_address(address: IpAddr) -> Result<(), ServerError> {
        match Self::in_container() {
            true => AddressRule::check_in_container(address),
            false => AddressRule::check(address),
        }
    }

    fn start(line: CommandLine) -> Result<(), ServerError> {
        Self::serve(line, StopSignal::new())
    }

    async fn stop_on_signal(stop: StopSignal, terminate: Termination) {
        Self::termination(terminate).await;
        stop.stop();
    }

    #[cfg(unix)]
    fn listen_for_termination() -> Termination {
        use tokio::signal::unix::{SignalKind, signal};
        signal(SignalKind::terminate()).ok()
    }

    #[cfg(not(unix))]
    fn listen_for_termination() -> Termination {
        None
    }

    #[cfg(unix)]
    async fn termination(terminate: Termination) {
        Self::terminate_or_interrupt(terminate).await;
    }

    #[cfg(unix)]
    async fn terminate_or_interrupt(terminate: Option<tokio::signal::unix::Signal>) {
        use futures_util::future;
        match terminate {
            Some(mut terminate) => {
                drop(future::select(Box::pin(terminate.recv()), Box::pin(signal::ctrl_c())).await)
            }
            None => drop(signal::ctrl_c().await),
        }
    }

    #[cfg(not(unix))]
    async fn termination(_terminate: Termination) {
        drop(signal::ctrl_c().await);
    }

    async fn serve_web(
        options: ServerOptions,
        state: ServerState,
        stop: StopSignal,
    ) -> Result<(), ServerError> {
        let shared = Arc::new(state);
        tokio::spawn(Self::stop_on_signal(
            stop.clone(),
            Self::listen_for_termination(),
        ));
        tokio::spawn(Self::refresh_buckets(Arc::clone(&shared)));
        let web = TcpListener::bind(options.listen).await?;
        let s3 = TcpListener::bind(options.s3_listen).await?;
        eprintln!("wharf-server: open http://{}", web.local_addr()?);
        eprintln!("wharf-server: S3 at http://{}", s3.local_addr()?);
        let web_app = WebApp::shared_router(&options, Arc::clone(&shared));
        let s3_app = S3App::router(shared);
        let s3_service = s3_app.into_make_service_with_connect_info::<SocketAddr>();
        let web_service = web_app.into_make_service_with_connect_info::<SocketAddr>();
        let serving = async {
            tokio::try_join!(
                axum::serve(web, web_service).with_graceful_shutdown(stop.clone().wait()),
                axum::serve(s3, s3_service).with_graceful_shutdown(stop.clone().wait())
            )
        };
        tokio::select! {
            served = serving => served.map(drop)?,
            () = Self::stop_is_late(stop.clone()) => {}
        }
        Ok(())
    }

    async fn stop_is_late(stop: StopSignal) {
        stop.wait().await;
        tokio::time::sleep(Self::LONGEST_STOP).await;
    }

    async fn refresh_buckets(state: Arc<ServerState>) {
        let mut ticks = tokio::time::interval(Self::BUCKET_REFRESH);
        loop {
            ticks.tick().await;
            state.buckets().refresh_account().await;
        }
    }

    fn open_mirrors(config_path: &Path, aws: AwsFiles, slot: &OnceLock<Arc<MirrorHost>>) {
        match MirrorHost::open(config_path, aws) {
            Ok(host) => drop(slot.set(Arc::new(host))),
            Err(error) => eprintln!("wharf-server: mirrors are off: {error}"),
        }
    }

    fn exit_code(result: Result<(), ServerError>) -> ExitCode {
        match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => Self::failure(&error),
        }
    }

    fn failure(error: &ServerError) -> ExitCode {
        eprintln!("wharf-server: {error}");
        ExitCode::FAILURE
    }
}
