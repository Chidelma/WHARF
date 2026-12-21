use std::sync::Arc;

type PasswordCheck = dyn Fn(&str, &str) -> bool + Send + Sync;

#[derive(Clone)]
pub struct MachineLogin {
    user: Option<String>,
    check: Arc<PasswordCheck>,
}

impl MachineLogin {
    pub fn system(in_container: bool) -> Self {
        match in_container {
            true => Self::off(),
            false => Self::of_this_computer(),
        }
    }

    pub fn off() -> Self {
        Self {
            user: None,
            check: Arc::new(|_, _| false),
        }
    }

    pub fn fixed(user: &str, password: &str) -> Self {
        let password = password.to_string();
        Self {
            user: Some(user.to_string()),
            check: Arc::new(move |_, given| given == password),
        }
    }

    pub fn is_on(&self) -> bool {
        self.user.is_some()
    }

    pub fn matches(&self, name: &str, password: &str) -> bool {
        let user = self.user_named(name.trim());
        self.password_fits(user, password)
    }

    fn user_named(&self, name: &str) -> Option<&str> {
        self.user.as_deref().filter(|user| *user == name)
    }

    fn password_fits(&self, user: Option<&str>, password: &str) -> bool {
        match user {
            Some(user) => (self.check)(user, password),
            None => false,
        }
    }

    #[cfg(unix)]
    fn of_this_computer() -> Self {
        let user = crate::UnixAccount::user().filter(|_| crate::PamLogin::is_there());
        Self {
            user,
            check: Arc::new(crate::PamLogin::check),
        }
    }

    #[cfg(windows)]
    fn of_this_computer() -> Self {
        Self {
            user: crate::WindowsLogin::user(),
            check: Arc::new(crate::WindowsLogin::check),
        }
    }

    #[cfg(not(any(unix, windows)))]
    fn of_this_computer() -> Self {
        Self::off()
    }
}
