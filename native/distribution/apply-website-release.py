"""Apply the bounded Organizer download update to the authoritative website source."""

import argparse
import hashlib
import json
import pathlib
import re

parser = argparse.ArgumentParser()
parser.add_argument('source', type=pathlib.Path)
parser.add_argument('--record', type=pathlib.Path, default=pathlib.Path(__file__).with_name('website-release.json'))
args = parser.parse_args()
record = json.loads(args.record.read_text())
for relative, expected in record['sourceHashes'].items():
    assert hashlib.sha256((args.source / relative).read_bytes()).hexdigest() == expected, f'Website changed: {relative}'

release = args.source / 'src/content/projects/it-organizer-release.ts'
if release.exists():
    release.write_text(
        "import { Project } from '@/types/project';\n\nexport const organizerRelease: Project = "
        + json.dumps(record['project'], ensure_ascii=False, indent=2)
        + ';\n\nexport const organizerGerman: Partial<Project> = '
        + json.dumps(record['german'], ensure_ascii=False, indent=2)
        + ';\n'
    )
    print('Updated existing Organizer download content; other products and rendering unchanged.')
    raise SystemExit(0)

index = args.source / 'src/content/projects/index.ts'
text = index.read_text()
start = text.index("  {\n    slug: 'it-organizer-pro'")
end = text.index("  {\n    slug: 'tuskcore-security-engine'", start)
text = text[:start] + '  organizerRelease,\n\n' + text[end:]
text = text.replace(
    "import { Project } from '@/types/project';",
    "import { Project } from '@/types/project';\nimport { organizerRelease } from './it-organizer-release';",
    1,
)
index.write_text(text)
release = args.source / 'src/content/projects/it-organizer-release.ts'
release.write_text(
    "import { Project } from '@/types/project';\n\nexport const organizerRelease: Project = "
    + json.dumps(record['project'], ensure_ascii=False, indent=2)
    + ';\n\nexport const organizerGerman: Partial<Project> = '
    + json.dumps(record['german'], ensure_ascii=False, indent=2)
    + ';\n'
)

types = args.source / 'src/types/project.ts'
text = types.read_text().replace(
    '  label: string;\n  url: string;', '  label: string;\n  labelEn?: string;\n  url: string;', 1
)
text = text.replace(
    '  downloads?: ProjectDownload[];',
    '  downloads?: ProjectDownload[];\n  legacyDownloads?: ProjectDownload[];\n  downloadNotice?: { de: string; en: string };',
)
types.write_text(text)
component = args.source / 'src/components/projects/ProjectsSection.tsx'
text = component.read_text().replace(
    "import { Project } from '@/types/project';",
    "import { Project } from '@/types/project';\nimport { organizerGerman } from '@/content/projects/it-organizer-release';",
    1,
)
text, count = re.subn(
    r"    if \(project.slug === 'it-organizer-pro' && lang === 'de'\) return \{.*?\n    \};",
    "    if (project.slug === 'it-organizer-pro' && lang === 'de') return { ...project, ...organizerGerman };",
    text,
    count=1,
    flags=re.S,
)
assert count == 1
start = text.index('                    {project.downloads?.length ? <div')
end = text.index('</div> : null}', start) + len('</div> : null}')
text = (
    text[:start]
    + '''                    {project.downloads?.length ? <section className="pt-4 space-y-3" aria-label={`${project.name} Downloads`}>
                      <h4 className="text-sm font-semibold text-[#F5F7FA]">{lang === 'de' ? 'Aktuelle Entwicklungsvorschau' : 'Current development preview'}</h4>
                      {project.downloadNotice && <p className="text-xs text-[#8B949E] leading-relaxed">{project.downloadNotice[lang]}</p>}
                      <div className="flex flex-wrap gap-2">{project.downloads.map((item, index) => <a key={item.url} href={item.url} className={`inline-flex items-center gap-2 px-3 py-2.5 rounded-lg text-xs font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#22D3D6] ${index === 0 ? 'bg-[#0EA5A8] text-[#080B0F] hover:bg-[#22D3D6]' : 'border border-[#0EA5A8]/50 text-[#22D3D6] hover:bg-[#0EA5A8]/10'}`}><Download className="w-4 h-4 shrink-0" aria-hidden="true" />{lang === 'en' ? item.labelEn || item.label : item.label}</a>)}</div>
                      {project.legacyDownloads?.length ? <details className="text-xs text-[#8B949E]">
                        <summary className="cursor-pointer py-2 text-[#DAE4ED]">{lang === 'de' ? 'Bisherige Ausgabe 0.5.0' : 'Previous release 0.5.0'}</summary>
                        <p className="pb-2 leading-relaxed">{lang === 'de' ? 'Frühere Tauri-Ausgabe mit eigener Oberfläche. Benötigt GTK 3, WebKitGTK 4.1 und OpenSSH.' : 'Earlier Tauri release with its own interface. Requires GTK 3, WebKitGTK 4.1 and OpenSSH.'}</p>
                        <div className="flex flex-wrap gap-3">{project.legacyDownloads.map(item => <a key={item.url} href={item.url} className="underline underline-offset-4 text-[#22D3D6]">{lang === 'en' ? item.labelEn || item.label : item.label}</a>)}</div>
                      </details> : null}
                    </section> : null}'''
    + text[end:]
)
component.write_text(text)
print('Updated only Organizer content, download rendering and the required optional types.')
