from pathlib import Path
import json
r=Path(__file__).resolve().parents[1]
m=json.loads((r/'kpm/manifest.json').read_text())
assert m['id']=='zlibrary' and 'kindlehf' in m['supported_platforms']
assert 'org.elinova.zlibraryd' in (r/'kpm/waf/config.xml').read_text()
assert (r/'reference/zlibrary.koplugin/zlibrary/api.lua').exists()
assert (r/'kpm/scriptlets/zlibrary.sh').exists()
print('layout checks passed')
