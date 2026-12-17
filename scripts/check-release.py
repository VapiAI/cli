"""Require production OAuth and API settings for public CLI releases."""
import argparse
import json
from pathlib import Path
import re

API = 'https://api.vapi.ai'
CLIENT = 'client_01M8SKAN9YC64JF3R6HT78MAXA'
AUTHORIZE = 'https://auth.mcp.vapi.ai/oauth2/authorize'
TOKEN = 'https://auth.mcp.vapi.ai/oauth2/token'


def validate(root):
    source = (root / 'cli/vapi/main.rs').read_text(encoding='utf-8')
    for field, expected in [('client_id', CLIENT), ('authorization_url', AUTHORIZE), ('token_url', TOKEN)]:
        matches = re.findall(r'\.' + field + r'\("([^"]+)"\)', source)
        if matches != [expected]:
            raise ValueError(f'Cannot verify production OAuth {field}')
    for phase in ('authorization', 'token', 'refresh'):
        if f'.{phase}_params([("resource", "{API}")])' not in source:
            raise ValueError(f'Cannot verify production OAuth {phase} resource')
    specs = sorted((root / 'cli/vapi').glob('openapi*.json'))
    if not specs:
        raise ValueError('Cannot verify the generated API server')
    for spec in specs:
        data = json.loads(spec.read_text(encoding='utf-8'))
        servers = data.get('servers') or []
        if not servers or servers[0].get('url') != API:
            raise ValueError('Cannot verify production default API server')
        flow = data.get('components', {}).get('securitySchemes', {}).get('bearer', {}).get('flows', {}).get('authorizationCode', {})
        for field, expected in [('authorizationUrl', AUTHORIZE), ('tokenUrl', TOKEN), ('refreshUrl', TOKEN)]:
            if flow.get(field) != expected:
                raise ValueError(f'Cannot verify production OpenAPI {field}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args()
    try:
        validate(args.root)
    except (ValueError, OSError, json.JSONDecodeError) as error:
        raise SystemExit(str(error)) from error
    print('Generated OAuth and default API settings match production.')
