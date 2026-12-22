import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from own_coverage import OwnCoverage


class OwnCoverageTest(unittest.TestCase):
    CLEAN = "3 passed, 0 failed.\\n  Health (server/controllers/Health.go)\\n    called   GetHealth\\n"
    OTHER_MISSING = CLEAN + "  Browse (client/shared/services/Browse.js)\\n    missing  open\\n"
    OWN_MISSING = CLEAN + "  Session (server/controllers/Session.go)\\n    missing  GetSession\\n"
    FAILED = "2 passed, 1 failed.\\n"
    NO_SUMMARY = "nothing ran\\n"

    def checked(self, realm: str, text: str) -> int:
        return OwnCoverage(realm, [sys.executable, "-c", f"print('{text}', end='')"]).run()

    def test_a_clean_run_passes(self) -> None:
        self.assertEqual(0, self.checked("server", self.CLEAN))

    def test_the_other_half_may_be_untested_here(self) -> None:
        self.assertEqual(0, self.checked("server", self.OTHER_MISSING))

    def test_an_untested_method_of_the_own_half_fails(self) -> None:
        self.assertEqual(1, self.checked("server", self.OWN_MISSING))

    def test_the_client_half_is_checked_for_the_client(self) -> None:
        self.assertEqual(1, self.checked("client", self.OTHER_MISSING))

    def test_a_failed_case_fails(self) -> None:
        self.assertEqual(1, self.checked("server", self.FAILED))

    def test_a_run_without_a_summary_fails(self) -> None:
        self.assertEqual(1, self.checked("server", self.NO_SUMMARY))

    def test_arguments_name_the_realm_and_the_command(self) -> None:
        checker = OwnCoverage.from_arguments(["client", "--", "kwyckr", "test", "--coverage"])
        self.assertEqual(("client", ["kwyckr", "test", "--coverage"]), (checker.realm, checker.command))

    def test_arguments_without_the_separator_are_refused(self) -> None:
        with self.assertRaises(SystemExit):
            OwnCoverage.from_arguments(["client", "kwyckr"])


if __name__ == "__main__":
    unittest.main()
