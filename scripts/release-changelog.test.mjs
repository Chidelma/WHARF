import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ReleaseChangelog } from './release-changelog.mjs';

const SAMPLE = [
  '# Changelog',
  '',
  '## [Unreleased]',
  '',
  '- Not yet released',
  '',
  '## [26.51.04] - 2026-12-17',
  '',
  '### Added',
  '- Battery forecast',
  '',
  '## [26.50.01] - 2026-12-07',
  '',
  '- First build',
].join('\n');

test('the latest release is the first versioned section', () => {
  assert.equal(new ReleaseChangelog(SAMPLE).latest().version, '26.51.04');
});

test('notes hold only the lines of that version', () => {
  assert.equal(new ReleaseChangelog(SAMPLE).notes('26.51.04'), '### Added\n- Battery forecast');
});

test('unreleased lines never reach the notes', () => {
  assert.doesNotMatch(new ReleaseChangelog(SAMPLE).notes('26.50.01'), /Not yet released/);
});

test('a same-day release number is accepted', () => {
  assert.equal(new ReleaseChangelog('## [26.51.04-1] - 2026-12-17\n- Fix').latest().version, '26.51.04-1');
});

test('a four-part month and week release number is accepted', () => {
  assert.equal(new ReleaseChangelog('## [26.12.04.01] - 2026-12-21\n- Fix').latest().version, '26.12.04.01');
});

test('a four-part same-day release number is accepted', () => {
  assert.equal(new ReleaseChangelog('## [26.12.04.01-1] - 2026-12-21\n- Fix').latest().version, '26.12.04.01-1');
});

test('a heading that is not a date version is refused', () => {
  assert.throws(() => new ReleaseChangelog('## [1.2.3]\n- Old style'), /YY\.MM\.WW\.DD/);
});

test('a five-part version is refused', () => {
  assert.throws(() => new ReleaseChangelog('## [26.12.04.01.02] - 2026-12-21\n- Too long'), /YY\.MM\.WW\.DD/);
});

test('a changelog with no release is refused', () => {
  assert.throws(() => new ReleaseChangelog('## [Unreleased]\n- Soon').latest(), /no released version/);
});

test('notes for a missing version are refused', () => {
  assert.throws(() => new ReleaseChangelog(SAMPLE).notes('26.01.01'), /no section/);
});
