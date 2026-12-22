import re
import subprocess
import sys


class OwnCoverage:
    SUMMARY = re.compile(r"^(\d+) passed, (\d+) failed\.$")
    CLASS_LINE = re.compile(r"^  \S+ \((?P<path>[^)]+)\)$")
    MISSING_LINE = re.compile(r"^    missing  (?P<method>\S+)$")
    USAGE = "usage: own_coverage.py <client|server> -- <test command with --coverage>"
    REALM_MARK = "/"
    SEPARATOR = "--"

    def __init__(self, realm: str, command: list[str]) -> None:
        self.realm = realm
        self.command = command

    @classmethod
    def from_arguments(cls, arguments: list[str]) -> "OwnCoverage":
        if len(arguments) < 3 or arguments[1] != cls.SEPARATOR:
            raise SystemExit(cls.USAGE)
        return cls(arguments[0], arguments[2:])

    def run(self) -> int:
        lines = self._output()
        problems = self._failed_tests(lines) + self._untested(lines)
        print("\n".join(problems))
        return int(bool(problems))

    def _output(self) -> list[str]:
        finished = subprocess.run(self.command, capture_output=True, text=True)
        text = finished.stdout + finished.stderr
        print(text, end="")
        return text.splitlines()

    def _failed_tests(self, lines: list[str]) -> list[str]:
        counts = self._counts(lines)
        return self._shape_problem(counts) + self._failure_problem(counts)

    def _counts(self, lines: list[str]) -> list[tuple[str, str]]:
        return [match.groups() for match in map(self.SUMMARY.match, lines) if match]

    def _shape_problem(self, counts: list[tuple[str, str]]) -> list[str]:
        if len(counts) == 1:
            return []
        return [f"own coverage: expected one test summary line, found {len(counts)}"]

    def _failure_problem(self, counts: list[tuple[str, str]]) -> list[str]:
        return [f"own coverage: {failed} test case(s) failed" for _, failed in counts if failed != "0"]

    def _untested(self, lines: list[str]) -> list[str]:
        problems = []
        path = ""
        for line in lines:
            path = self._class_path(line, path)
            problems.extend(self._own_missing(line, path))
        return problems

    def _class_path(self, line: str, current: str) -> str:
        found = self.CLASS_LINE.match(line)
        return found.group("path") if found else current

    def _own_missing(self, line: str, path: str) -> list[str]:
        found = self.MISSING_LINE.match(line)
        if not (found and path.startswith(self.realm + self.REALM_MARK)):
            return []
        return [f"own coverage: {path} {found.group('method')} has no test case"]


if __name__ == "__main__":
    sys.exit(OwnCoverage.from_arguments(sys.argv[1:]).run())
