"""Verify compiler probe verdicts without starting Cargo or waiting on a clock."""

import io
import os
import unittest
from contextlib import redirect_stderr
from unittest.mock import patch

from cargo_preflight_case import (
    ADVICE,
    LOCK_NOTE,
    LOCK_WAIT,
    NO_WRAPPER,
    load_preflight,
)


class ProbeResultTests(unittest.TestCase):
    def report(self, status, cargo_stderr, limit="0.5"):
        preflight = load_preflight()
        with io.TextIOWrapper(io.BytesIO(), encoding="utf-8", newline="") as stderr:
            with redirect_stderr(stderr), patch.dict(os.environ, {}, clear=True):
                result = preflight.report_probe_result(limit, status, cargo_stderr)
            stderr.flush()
            return result, stderr.buffer.getvalue().decode()

    def test_success_ignores_stderr(self):
        self.assertEqual(self.report(0, LOCK_WAIT.encode()), (0, ""))

    def test_a_cache_lock_counts_as_an_answer_after_failure_or_timeout(self):
        for status in (101, None):
            with self.subTest(status=status):
                self.assertEqual(self.report(status, LOCK_WAIT.encode()), (0, LOCK_NOTE))

    def test_cargos_own_exit_code_or_signal_does_not_count_as_a_timeout(self):
        for status in (124, -9):
            with self.subTest(status=status):
                self.assertEqual(self.report(status, b""), (1, (
                    f"error: Cargo could not query the Rust compiler (compiler wrapper: {NO_WRAPPER}):\n"
                    + ADVICE
                )))

    def test_a_timed_out_probe_reports_the_original_limit_and_stderr(self):
        self.assertEqual(self.report(None, b"   Compiling nothing\n", "0.01m"), (1, (
            f"error: Cargo got no answer to `rustc -vV` within 0.01ms (compiler wrapper: {NO_WRAPPER}).\n"
            "Every build would hang the same way; a stalled sccache server is the usual cause.\n"
            "   Compiling nothing\n" + ADVICE
        )))
