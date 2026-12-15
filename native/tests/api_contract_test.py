"""Every backend method the native frontend calls must exist in the backend's dispatcher.

Frontend and backend talk JSON-RPC with method names as plain strings on both sides. A renamed or
removed backend command would otherwise only show up as a runtime error in the running app.
"""

import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAME = r'"([a-z][a-z0-9-]*)"'
# Places where the frontend names a backend method: direct calls, dispatch, and forms that submit.
FORM = re.compile(r'Form::(?:new|from_entity)\(\s*"[^"]*",\s*' + NAME)
# Local client handoff or consent dialogs. Explicit call/dispatch sites still count as RPCs.
LOCAL_FORMS = {'quick-rdp', 'rdp-paste', 'rdp-record', 'rdp-snapshot'}
FRONTEND_PATTERNS = [
    re.compile(r'\.(?:call|dispatch)\(\s*' + NAME),
    FORM,
]
BACKEND_PATTERNS = [re.compile(r'case ' + NAME + r'\s*:'), re.compile(r'method == ' + NAME)]
# Only used by the frontend's own test harness against a fault-injecting test backend.
TEST_ONLY = {'fault-response'}


def production_source(path):
    text = path.read_text()
    # Unit tests live at the end of each module behind #[cfg(test)].
    return text.split('#[cfg(test)]')[0]


def frontend_methods():
    methods = {}
    for path in sorted((ROOT / 'native/frontend/src').glob('*.rs')):
        if path.name.startswith('ui_') or path.stem.endswith('_test') or path.stem.endswith('_tests'):
            continue
        source = production_source(path)
        for pattern in FRONTEND_PATTERNS:
            for match in pattern.finditer(source):
                if pattern is FORM and match.group(1) in LOCAL_FORMS:
                    continue
                line = source.count('\n', 0, match.start()) + 1
                methods.setdefault(match.group(1), f'{path.relative_to(ROOT)}:{line}')
    return methods


def backend_methods():
    source = (ROOT / 'native/backend/Api.cs').read_text()
    return {name for pattern in BACKEND_PATTERNS for name in pattern.findall(source)}


class ApiContractTests(unittest.TestCase):
    def test_frontend_calls_only_existing_backend_methods(self):
        frontend = frontend_methods()
        backend = backend_methods()
        self.assertGreater(len(frontend), 60, 'Aufrufmuster der Oberfläche nicht mehr erkannt; Test anpassen')
        self.assertGreater(len(backend), 80, 'Dispatcher des Backends nicht mehr erkannt; Test anpassen')
        missing = {name: where for name, where in frontend.items() if name not in backend and name not in TEST_ONLY}
        self.assertEqual(missing, {}, 'Die Oberfläche ruft Methoden auf, die das Backend nicht kennt')


if __name__ == '__main__':
    unittest.main()
