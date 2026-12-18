"""Exercise release refusal against generated-CLI fixtures without publishing."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

path = Path(__file__).with_name('check-release.py')
spec = importlib.util.spec_from_file_location('check_release', path)
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)


class ReleaseGuardTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        folder = self.root / 'cli/vapi'
        folder.mkdir(parents=True)
        self.source = (path.parent.parent / 'cli/vapi/main.rs').read_text(encoding='utf-8')
        self.spec = json.loads((path.parent.parent / 'cli/vapi/openapi0.json').read_text(encoding='utf-8'))
        self.main = folder / 'main.rs'
        self.openapi = folder / 'openapi0.json'
        self.main.write_text(self.source, encoding='utf-8')
        self.openapi.write_text(json.dumps(self.spec), encoding='utf-8')

    def test_checked_in_registration_passes(self):
        guard.validate(self.root)

    def test_each_oauth_setting_must_match_production(self):
        for original, replacement in [
            (guard.CLIENT, 'client_01M721J47S27BS1GSXK1780TSR'),
            (guard.CLIENT, 'another-client'),
            (guard.AUTHORIZE, 'https://staging-auth.vapi.ai/authorize'),
            (guard.TOKEN, 'https://staging-auth.vapi.ai/token'),
        ]:
            with self.subTest(original=original):
                self.main.write_text(self.source.replace(original, replacement), encoding='utf-8')
                with self.assertRaises(ValueError):
                    guard.validate(self.root)

    def test_each_resource_must_match_production(self):
        for phase in ('authorization', 'token', 'refresh'):
            with self.subTest(phase=phase):
                param = f'.{phase}_params([("resource", "{guard.API}")])'
                self.main.write_text(self.source.replace(param, param.replace(guard.API, 'https://api-mcp-poc.vapi.local')), encoding='utf-8')
                with self.assertRaisesRegex(ValueError, phase + ' resource'):
                    guard.validate(self.root)

    def test_staging_spec_blocks_release(self):
        for field in ('authorizationUrl', 'tokenUrl', 'refreshUrl'):
            with self.subTest(field=field):
                data = json.loads(json.dumps(self.spec))
                data['components']['securitySchemes']['bearer']['flows']['authorizationCode'][field] = 'https://staging-auth.vapi.ai'
                self.openapi.write_text(json.dumps(data), encoding='utf-8')
                with self.assertRaisesRegex(ValueError, field):
                    guard.validate(self.root)
        self.spec['servers'][0]['url'] = 'https://staging-api.vapi.ai'
        self.openapi.write_text(json.dumps(self.spec), encoding='utf-8')
        with self.assertRaisesRegex(ValueError, 'default API server'):
            guard.validate(self.root)

    def test_unrecognized_generated_auth_fails_closed(self):
        (self.root / 'cli/vapi/main.rs').write_text('fn main() {}', encoding='utf-8')
        with self.assertRaisesRegex(ValueError, 'Cannot verify'):
            guard.validate(self.root)


if __name__ == '__main__':
    unittest.main()
