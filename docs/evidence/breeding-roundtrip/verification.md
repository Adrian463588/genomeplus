# GP-RFC-013 breeding bundle verification

## Scope

Resumed clean `main` at `cfec2ee`. That commit added the breeding workbench and recorded the original B0–B8 verification. The desktop exposed the BrAPI-profile exporter. The workspace importer could append duplicate observations, recreate trials from observation rows and disconnect observations from their accession codes. The exporter capped observations at 5,000.

The continuation closes B1 metadata exchange using the existing schema. [Acceptance specification](../../specs/breeding-bundle-roundtrip.md) · [BrAPI 2.1 specification](https://github.com/plantbreeding/BrAPI/tree/brapi-V2.1)

## Checks

| Check | Result |
| --- | --- |
| RED → GREEN | The regression test reproduced an extra observation on the second import. The corrected import is transactional and preserves repeated source records, legacy accession keys, missing measurements and the original trial metadata. |
| Rust workspace | 29 standard tests and doc tests passed. Both opt-in tests passed with the provisioned breeding datasets and isolated local Ollama. Format and Clippy with `-D warnings` passed. |
| Independent numerical checks | 9 of 9 existing breeding oracles passed on the public/reference and explicitly labeled test inputs. |
| Frontend | TypeScript, Vite and eight Playwright checks passed. The production entry chunk fell from 103.33 to 96.98 kB gzip. The breeding route loads separately at 7.53 kB gzip. |
| Design | Four light/dark state frames built through headless FigCraft MCP and reviewed at the rendered size. [Editable source](../../design/breeding-bundle.figcraft) |
| Dependency audit | npm and RustSec reported zero vulnerabilities. RustSec still reports its existing maintenance advisory for transitive Chrono. |

## Release scope

The Windows release candidate uses the normal application identifier and existing NSIS settings. Native testing uses an isolated application identifier on the developer host. Authenticode signing and clean-VM offline acceptance remain open. Dedicated polyploid relationship models remain a separate research scope under the existing ADR.
