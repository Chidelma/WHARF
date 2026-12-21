import { execFileSync } from 'node:child_process';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

export class ReleaseChangelog {
  static VERSION_HEADING = /^## \[(\d{2}(?:\.\d{2}){2,3}(?:-\d+)?)\] - (\d{4}-\d{2}-\d{2})$/;
  static UNRELEASED_HEADING = '## [Unreleased]';
  static SECTION_START = '## ';

  /** @param {string} markdown */
  constructor(markdown) {
    /** @type {{version: string, date: string, lines: string[]}[]} */
    this.releases = ReleaseChangelog.parse(markdown.replace(/\r\n/g, '\n').split('\n'));
  }

  /** @returns {{version: string, date: string, lines: string[]}} */
  latest() {
    return ReleaseChangelog.first(this.releases);
  }

  /** @param {string} version @returns {string} */
  notes(version) {
    return ReleaseChangelog.find(this.releases, version).lines.join('\n').trim();
  }

  /** @param {string[]} lines */
  static parse(lines) {
    const releases = [];
    let current = null;
    for (const line of lines) {
      current = ReleaseChangelog.readLine(line, current, releases);
    }
    return releases;
  }

  /** @param {string} line @param {object | null} current @param {object[]} releases */
  static readLine(line, current, releases) {
    if (!line.startsWith(ReleaseChangelog.SECTION_START)) {
      current?.lines.push(line);
      return current;
    }
    return ReleaseChangelog.startSection(line, releases);
  }

  /** @param {string} line @param {object[]} releases */
  static startSection(line, releases) {
    if (line === ReleaseChangelog.UNRELEASED_HEADING) {
      return null;
    }
    const release = ReleaseChangelog.heading(line);
    releases.push(release);
    return release;
  }

  /** @param {string} line */
  static heading(line) {
    const match = ReleaseChangelog.VERSION_HEADING.exec(line);
    if (!match) {
      throw new Error(`CHANGELOG.md heading "${line}" must look like "## [YY.MM.WW.DD] - YYYY-MM-DD".`);
    }
    return { version: match[1], date: match[2], lines: [] };
  }

  /** @param {object[]} releases */
  static first(releases) {
    if (releases.length === 0) {
      throw new Error('CHANGELOG.md has no released version.');
    }
    return releases[0];
  }

  /** @param {object[]} releases @param {string} version */
  static find(releases, version) {
    const release = releases.find((entry) => entry.version === version);
    if (!release) {
      throw new Error(`CHANGELOG.md has no section for ${version}.`);
    }
    return release;
  }
}

export class ReleaseCommand {
  /** @param {string[]} words */
  constructor(words) {
    /** @type {Map<string, string>} */
    this.options = ReleaseCommand.options(words);
    /** @type {ReleaseChangelog} */
    this.changelog = new ReleaseChangelog(readFileSync('CHANGELOG.md', 'utf8'));
  }

  run() {
    const actions = { detect: () => this.detect(), notes: () => this.writeNotes(), verify: () => this.verify() };
    ReleaseCommand.action(actions, this.options.get('mode'))();
  }

  detect() {
    const version = this.changelog.latest().version;
    const tag = `v${version}`;
    const lines = [`version=${version}`, `tag=${tag}`, `should_release=${!ReleaseCommand.tagExists(tag)}`];
    appendFileSync(this.options.get('github-output'), `${lines.join('\n')}\n`);
    console.log(lines.join('\n'));
  }

  writeNotes() {
    const common = readFileSync(this.options.get('append'), 'utf8');
    const notes = `${this.changelog.notes(this.options.get('version'))}\n\n${common}`;
    writeFileSync(this.options.get('out'), notes);
  }

  verify() {
    console.log(`CHANGELOG.md is valid; latest release ${this.changelog.latest().version}.`);
  }

  /** @param {Record<string, () => void>} actions @param {string | undefined} mode */
  static action(actions, mode) {
    if (!(mode in actions)) {
      throw new Error('Use --detect, --notes or --verify.');
    }
    return actions[mode];
  }

  /** @param {string} tag */
  static tagExists(tag) {
    return execFileSync('git', ['tag', '--list', tag], { encoding: 'utf8' }).trim() === tag;
  }

  /** @param {string[]} words */
  static options(words) {
    const options = new Map([['mode', words[0]?.replace(/^--/, '')]]);
    for (let index = 1; index < words.length; index += 2) {
      options.set(words[index].replace(/^--/, ''), words[index + 1]);
    }
    return options;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  new ReleaseCommand(process.argv.slice(2)).run();
}
