"""Check per-frame fault counts with generated binary captures."""

from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from faultbook import RECORD, book


def fault(tick, block):
    return tick, block, 0, 0, 1, 1


def frame(tick, number):
    return tick, number, 0, 0, 1, 0


class FaultBookWindowTest(unittest.TestCase):
    def report(self, events):
        with TemporaryDirectory() as temp:
            path = Path(temp) / "capture.bin"
            path.write_bytes(b"".join(RECORD.pack(*event) for event in events))
            output = StringIO()
            with redirect_stdout(output):
                book(path, 1_000_000)
        return output.getvalue()

    def test_per_frame_rates_include_the_first_recorded_frame(self):
        events = []
        for index in range(40):
            events.extend(fault(index * 1000 + 100, block) for block in range(10))
            events.append(frame((index + 1) * 1000, index + 1))
        report = self.report(events)
        self.assertIn("frames: 40 over 39.0 ms (1.0 ms a frame)", report)
        self.assertIn("records per frame: fault 10.0, frame 1.0", report)
        self.assertIn("faults under the guards' lock, per frame 10.0", report)

    def test_hot_threshold_is_three_quarters_of_recorded_frames(self):
        events = []
        for index in range(5):
            if index < 3:
                events.append(fault(index * 1000 + 200, 1))
            if index < 4:
                events.append(fault(index * 1000 + 300, 2))
            events.append(frame((index + 1) * 1000, index + 1))
        self.assertIn("blocks faulting in three frames of four or more: 1,", self.report(events))

    def test_last_marker_excludes_the_boundary_and_trailing_records(self):
        events = [fault(100, 1), frame(1000, 1), fault(4000, 1), frame(4000, 4),
                  frame(2000, 2), frame(3000, 3), fault(4500, 1), fault(1900, 1)]
        report = self.report(events)
        self.assertIn(": 8 records\n", report)
        self.assertIn("frames: 4 over 3.0 ms (1.0 ms a frame)", report)
        self.assertIn("records per frame: frame 1.0, fault 0.5", report)
        self.assertIn("blocks faulting in three frames of four or more: 0,", report)

    def test_no_frame_markers_still_summarizes_the_capture(self):
        self.assertIn("records per frame: fault 1.0", self.report([fault(100, 1)]))


if __name__ == "__main__":
    unittest.main()
