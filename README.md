# rentlyClaudeNote — «Claude ажил» гүйцэтгэгч (Rust, Windows Service)

`autologRust`-ийн бүтэцтэй ижил: `rentlyClaudeNote.exe`-ийн хажууд `config.toml`, `rentlyClaudeNote.log`, `data/` байна.

Ялгаа нь өгөгдлөө serverKhyanalt-аас биш, turees-ийн **«Claude ажил»** цонхны (`/khyanalt/claudeAjil`, зөвхөн Zevtabs `CAdmin1`) ажлын жагсаалтаас авна. Цонхонд ажлын тайлбар бичиж, зураг (Ctrl+V screenshot) хавсаргаж, ажиллах repo-г сонгоод **«Claude-д илгээх»** дарна. Service `shalgakh_secs` тутам шалгаж, хүлээгдэж буй ажлыг хуучнаас нь эхэлж нэг нэгээр нь `claude -p`-ээр гүйцэтгэнэ.

## Ажлын төлөв

| Төлөв | Утга |
|---|---|
| `noorog` | Бичиж байгаа — service авахгүй |
| `shine` | «Claude-д илгээх» дарсан, хүлээгдэж байна |
| `khiigdej` | Service авсан, Claude ажиллаж байна (цонхонд явц 10 сек тутам шинэчлэгдэнэ) |
| `asuult` | Claude ажлын явцад таны шийдэх зүйлтэй тулгарч асуулт тавьсан — цонхонд хариулж «Хариулаад Claude-д илгээх» (эсвэл «Асуултгүй үргэлжлүүлэх») → `shine` |
| `duussan` / `aldaa` | Үр дүн, өөрчлөгдсөн файлууд, зардал цонхонд харагдана. «Дахин ажиллуулах» → `shine` |
| `tsutsalsan` | Цонхноос цуцалсан — service ажиллаж байсан бол Claude-г зогсооно |

## Endpoint-ууд (`tureesBack routes/claudeAjilRoute.js`)

| Endpoint | Хэрэглээ |
|---|---|
| `POST /ajiltanNevtrey` | JWT (config-д `token` байхгүй эсвэл 401 болсон үед) |
| `GET /claudeAjil?tuluv=shine` | Хүлээгдэж буй ажлууд (хуучнаас нь) |
| `POST /claudeAjil/:id/avya` | `shine → khiigdej` atomic түгжилт. 409 бол өөр service авсан → алгасна |
| `GET /zuragAvya/claudeAjil/<baiguullagiinId>/<id>` | Хавсаргасан зураг → `data/<ajilId>/zurag-N.png` |
| `POST /claudeAjil/:id/asuult` | `khiigdej → asuult`: шинэ асуулт (хариулсан өмнөхүүд дээр нэмэгдэнэ), Claude-ийн тэмдэглэл (`oilgolt`), тэр хүртэлх өөрчлөлт, зардал |
| `POST /claudeAjil/:id/khariult` | (цонх) хариулт эсвэл `algasakh` → `shine` |
| `POST /claudeAjil/:id/yavts` | 15 сек тутам явцын мөрүүд; хариуны `tuluv = tsutsalsan` бол Claude-г зогсооно |
| `POST /claudeAjil/:id/ur` | `duussan`/`aldaa`, Claude-ийн тайлан, `git status` мөрүүд, зардал |

Бүгд `tokenShalgakh` + `adminShalgay` (Zevtabs `CAdmin1`)-аар хамгаалагдсан (`zuragAvya`-аас бусад).

## Repo

Цонхонд `tureesBack`, `turees`, `parking-v2`, `quickqpaypackv2` сонгоно (`models/claudeAjil.js` `REPOS`). Нэр бүрийн local замыг `config.toml`-ийн `[repos]`-д тохируулна. Эхний repo нь Claude-ийн ажлын хавтас, бусад нь `--add-dir`.

`bokhir_repo_zuvshuurukh = false` (анхдагч) үед сонгосон repo-д commit хийгдээгүй өөрчлөлт байвал Claude ажиллуулахгүй, ажил `aldaa` болно — commit хийгээд «Дахин ажиллуулах».

`git_pull = true` (анхдагч) үед ажил эхлэхийн өмнө **service өөрөө** repo бүрт `git pull --ff-only` хийнэ — Claude хамгийн сүүлийн код дээр ажиллаж, дараа нь таны `git pull` merge зөрчилтэй болохоос сэргийлнэ. Цэвэр repo-г шинэчилж чадаагүй бол (сүлжээ, салаалсан local commit) ажил `aldaa` болно. Өмнөх ээлжийн commit хийгдээгүй өөрчлөлттэй repo-д pull зөрчилтэй бол git юу ч өөрчлөхгүй тул ⚠ анхааруулаад үргэлжлүүлнэ. Upstream-гүй branch-ийг алгасна. Claude-д `git pull` эрх өгөхгүй (ажлын дунд код солигдохгүй).

`[claude] avtomat_push`-д нэрлэсэн repo-д (жишээ нь `["irtsBack", "irtsWeb"]`) ажил **амжилттай** дуусахад service өөрөө Claude-ийн өөрчилсөн файлуудыг л `git add` → `git commit` (гарчиг = ажлын гарчиг) → `git push` хийнэ (`src/push.rs`). Хэрэглэгчийн өөрчлөлт, `.env*` commit-д орохгүй; урьдчилан stage хийсэн зүйл байвал commit хийхгүй. Force push хийхгүй — remote урагшилсан бол нэг удаа `pull --rebase --autostash`, зөрчилтэй бол rebase-ийг цуцалж commit local-д үлдэнэ. Үр дүн цонхны явц ба тайланд `⬆`/`⚠` мөрөөр харагдана. Бусад repo-д commit/push-ийг хүн хийсээр.

`--add-dir` repo-уудын `CLAUDE.md` ч ачаалагдана (`CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`).

## Doc жагсаалт

Ажил бүрт `git pull`-ийн дараа service сонгосон системийн repo бүрийн `.md`/`.mdx` файлыг (`git ls-files`, ignore хийснээс бусад) prompt-ийн «Doc жагсаалт»-д оруулна ([src/doc.rs](src/doc.rs)): зам, хэмжээ, гарчиг ба дэд гарчгууд. **Агуулгыг оруулахгүй** — Claude ажилд хамаарахыг нь л нээж, уншсанаа тайлангийн «Уншсан doc»-д бичнэ. 20 KB-аас том файлыг Grep-ээр хайна, repo бүрээс дээд тал нь 40 doc. `CLAUDE.md` (автоматаар ачаалагдана), `SKILL.md`, `.claude`/`.github` зэрэг далд хавтас орохгүй. Жагсааж чадаагүй repo-г явцын логт `⚠` мөрөөр харуулж, ажлыг үргэлжлүүлнэ. Шинэ doc-ийг тодорхой гарчигтай бичвэл Claude зөв олно.

Байнга мөрдөх дүрмийг repo-гийн `CLAUDE.md`-д бичнэ (автоматаар ачаалагдана). Үүнээс гадна `[claude] zaaval_doc` (жишээ нь `["sukhWeb/docs/system-knowledge"]`, анхдагч нь хоосон) доторх `.md` бүр «ЗААВАЛ УНШ» тэмдэгтэй, жагсаалтын эхэнд орж, тухайн repo орсон ажил бүрт бүтнээр нь уншигдана. Doc дахь стандарт, шалгах жагсаалтыг Claude дагаж дүнг тайланд бичнэ; prompt-той зөрвөл prompt давамгайлна.

Ажил дуусахад Claude өөрчилсөн repo бүрийнхээ `CLAUDE.md`-г шалгаж, худал болсон мэдээлэл эсвэл шинэ байнгын дүрэм байвал **зөвхөн тэр хэсгийг** засна. Ажлын түүх бичихгүй, өөрчлөх зүйлгүй бол хөндөхгүй, файлгүй repo-д шинээр үүсгэхгүй. Дүн тайлангийн «CLAUDE.md шинэчлэл»-д гарна. Засвар нь бусад өөрчлөлтийн адил working tree-д үлдэх тул кодтой нь хамт хянаж commit хийнэ (`avtomat_push` repo-д автоматаар орно).

## Тодруулах асуулт (зөвхөн зайлшгүй үед)

Claude ажлыг **шууд гүйцэтгэнэ** — тодорхой ажилд юу ч асуухгүй. Харин кодоос тодорхойлох боломжгүй, хэрэглэгчийн шийдэх зүйлтэй (бизнесийн дүрэм, хэд хэдэн зөв хувилбартай шийдэл, хамрах хүрээ г.м.) тулгарвал таамаглахгүй, зогсоод асуумж буцаана. Claude-ийн эцсийн хариу `--json-schema`-ээр `{ tailan, asuultuud }` бүтэцтэй ирнэ (≤4 асуулт, асуулт бүрт 2-4 сонголт, санал болгох сонголттой).

- `asuultuud` хоосон → ажил `duussan`, `tailan` нь тайлан.
- Асуулттай → ажил `asuult` төлөвт орно. `tailan` (юу олсон, юу хийсэн) `oilgolt`-д, тэр хүртэлх commit хийгдээгүй өөрчлөлт `zasvarlasan`-д хадгалагдана. Цонхонд хариулахад `shine` болж, Claude хариулсан асуултуудыг prompt-ийн «Тодруулга»-аас, тэмдэглэлээ «өмнөх тэмдэглэл»-ээс уншиж, өмнөх өөрчлөлтийнхөө дээр зогссон газраасаа үргэлжлүүлнэ. Шаардлагатай бол дахин асууж болно (хариулсан асуулт хадгалагдана). «Асуултгүй үргэлжлүүлэх» бол санал болгосон сонголтуудыг ашиглана.
- Ажил дээр «Тодорхойгүй зүйл гарвал Claude надаас асууж болно»-г унтраавал schema асуулт зөвшөөрөхгүй (`maxItems: 0`) — Claude өөрөө хамгийн боломжит хувилбарыг сонгоно.
- Асуулт тавьсан ажиллагааны зардал `asuultZardalUsd`-д нэмэгдэнэ. Автомат commit/push зөвхөн `duussan` үед.
- `structured_output` ирээгүй бол ажил `aldaa` болно (өөрчлөлт `zasvarlasan`-д бүртгэгдэнэ).

## Claude-ийн хамгаалалт

Read/Glob/Grep/Edit/Write, `git status/diff/log/show` (`git -C <repo>` хэлбэрээр ч), `node --test/--check`, `npm test`, `npm run lint/build`, `npx tsc/eslint` зөвшөөрөгдсөн. Хориотой: `git commit/push/pull/reset/checkout/switch/restore/clean/stash/rebase/merge/revert/cherry-pick/am/apply/config`, `npm install/publish`, `pm2`, WebFetch/WebSearch. `--max-budget-usd`, `timeout_min`. `Skill` хэрэгсэл зөвшөөрөгдсөн тул `~/.claude/skills`-д суулгасан skill-үүдийг (tdd, diagnosing-bugs, codebase-design, ui-ux-pro-max г.м.) ашиглана; skill-ийн туслах script-ээс зөвхөн `SKILL_SCRIPTUUD`-д бүртгэсэнийг үнэмлэхүй замаар нь ажиллуулна:

- `ui-ux-pro-max/scripts/search.py` (Python 3)
- `design-taste-frontend/scripts/*.mjs` болон `assets/{layout,backgrounds}/*.mjs` — нэр бүрээр нь бүртгэсэн (Node 22+). Суулгах: `npx skills add -g https://github.com/Leonxlnx/taste-skill --skill design-taste-frontend`
- `impeccable/scripts/impeccable[.cmd] <verb>` — зөвхөн `IMPECCABLE_VERBUUD`-д бүртгэсэн verb. `hooks`, `doctor --fix`, `pin` (тохиргоо бичнэ), `live*`, `serve-question` (background server) хориотой. Суулгах: `npx impeccable install -y --providers=claude --user --no-hooks`

Skill-ийг **user scope**-оор (`~/.claude/skills`) суулгана. Repo доторх `.claude/skills/`-ийн script-ийг зөвшөөрөхгүй: Claude repo-д Edit/Write эрхтэй тул script-ийг дарж бичээд ажиллуулж чадна. Өөрчлөлт зөвхөн working tree-д үлдэнэ — өөрөө хянаж commit эсвэл буцаана.

## Процесс, нөөцийн хязгаар

Ажил бүрийн Claude ба түүний асаасан бүх процесс (dev server, хөтөч, MCP, script) нэг Windows Job Object-д орно ([src/protsess.rs](src/protsess.rs)). Ажил дуусах, цуцлах, timeout болох, service зогсох эсвэл унахад бүгд хамт унтарна. `[claude]` хэсгийн `ram_gb` (анхдагч 6), `cpu_khuvi` (анхдагч 50) нь нэг ажлын дээд хязгаар, 0 бол хязгааргүй. Хязгаар ажил бүрт тусдаа тул `zereg_max × ram_gb`-г компьютерийн RAM-аас бага байлга.

Ажил дуусах, унах, timeout болоход явцын логт `📊 RAM: …` мөр бичигдэнэ: ажлын дээд хэрэглээ ба ажиллах хугацаанд компьютерийн сул санах ой (RAM + pagefile) хамгийн багадаа хэд байсан. «Claude процесс унасан (0xC0000409)» бол энэ мөрийн `⚠`-ээс аль хязгаарт тулсныг хар; `⚠` байхгүй бол шалтгаан өөр байж болно (сул санах ойг 2 секунд тутам хэмждэг тул богино оргил алдагдаж болно).

## Дизайныг зурагтай харьцуулах

Ажил бүрт `data/<ajilId>/shalgalt/` хавтас үүсэж, дотор нь `zuragBolgokh.mjs` туслах бичигдэнэ. Claude зөвхөн энэ хавтсан дахь script-ээ `node`-оор ажиллуулж, үр дүнг Edge/Chrome-оор PNG болгоод хавсаргасан загвар зурагтай таартал харьцуулна. Анхдагч загвар нь Opus 5.5 — `claude-opus-5-5` (`[claude] model`).

`data/<ajilId>/` дотор `prompt.md`, татсан зургууд, `shalgalt/`, `claude.jsonl` (бүх stream event — аудит) хадгалагдана.

## Ашиглах

```powershell
cargo build --release
copy config.example.toml target\release\config.toml   # nuutsUg эсвэл token, [repos] бөглөнө

target\release\rentlyClaudeNote.exe once   # нэг удаа шалгаж хүлээгдэж буй ажлыг гүйцэтгэнэ
target\release\rentlyClaudeNote.exe run    # console горим

# Administrator PowerShell:
target\release\rentlyClaudeNote.exe install
sc config RentlyClaudeNote obj= ".\pc" password= "<Windows нууц үг>"
sc start RentlyClaudeNote
sc stop  RentlyClaudeNote
target\release\rentlyClaudeNote.exe uninstall
```

**Service ба Claude-ийн нэвтрэлт:** LocalSystem account-д Claude-ийн нэвтрэлт байхгүй тул service-ийг Claude нэвтэрсэн Windows хэрэглэгчээр ажиллуулна (дээрх `sc config`), эсвэл Task Scheduler-ээр нэвтрэх үед `rentlyClaudeNote.exe run`.

Service зогсоход ажиллаж байсан Claude зогсож ажил `khiigdej`-д үлдэнэ; дараагийн эхлэлд тухайн компьютерийн (`COMPUTERNAME`) гацсан ажлуудыг `aldaa` болгоно.
