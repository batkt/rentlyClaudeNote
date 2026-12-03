// Ажлын prompt-д оруулах doc-ийн жагсаалт: зам, хэмжээ, гарчгууд. Агуулгыг оруулахгүй —
// Claude жагсаалтаас ажилд хамаарахыг нь л нээнэ. Ажил бүрт (git pull-ийн дараа) repo-гоос
// шинээр гаргадаг тул хуучрахгүй.

use crate::claude::{git, tovch};
use std::{fs, io::Read, path::Path, time::Duration};

/// Нэг repo-гоос жагсаах дээд тоо — prompt хэт томрохоос сэргийлнэ
const DOC_MAX: usize = 40;
/// Үүнээс том файлыг бүтнээр уншуулахгүй, Grep-ээр хайлгана
const TOM_KB: u64 = 20;
/// Гарчгийг файлын эхний хэсгээс л хайна
const EKHNII_BYTE: u64 = 16 * 1024;
const DED_GARCHIG_MAX: usize = 6;
const GARCHIG_TEMDEGT: usize = 200;

/// Жагсаалтад орох doc эсэх. `CLAUDE.md`-г Claude Code өөрөө ачаалдаг; `.claude`,
/// `.github` зэрэг далд хавтас, skill-ийн файл нь системийн doc биш.
fn doc_mun(zam: &str) -> bool {
    let baga = zam.to_lowercase();
    let ner = baga.rsplit('/').next().unwrap_or(&baga);
    (ner.ends_with(".md") || ner.ends_with(".mdx"))
        && !["claude.md", "claude.local.md", "skill.md"].contains(&ner)
        && !baga.split('/').any(|k| k.starts_with('.') || k == "node_modules")
}

/// `zaaval_doc` ("<repo>/<хавтас эсвэл файл>") тохиргоонд багтсан doc эсэх
fn zaaval_mun(zaaval: &[String], ner: &str, zam: &str) -> bool {
    let buten = format!("{ner}/{zam}").to_lowercase();
    zaaval.iter().any(|z| {
        let z = z.trim().replace('\\', "/").to_lowercase();
        let z = z.trim_end_matches('/');
        !z.is_empty() && buten.strip_prefix(z).is_some_and(|u| u.is_empty() || u.starts_with('/'))
    })
}

/// Эхний гарчиг ба `## ` дэд гарчгууд. Код блок доторх `#` мөрийг тооцохгүй.
fn garchguud(aguulga: &str) -> String {
    let mut kod = false;
    let mut ekhnii = None;
    let mut ded = Vec::new();
    for mur in aguulga.lines().map(|m| m.trim_start_matches('\u{feff}')) {
        if mur.trim_start().starts_with("```") {
            kod = !kod;
            continue;
        }
        let tuvshin = mur.chars().take_while(|c| *c == '#').count();
        let Some(g) = mur[tuvshin..].strip_prefix(' ').map(str::trim) else {
            continue;
        };
        if kod || tuvshin == 0 || g.is_empty() {
            continue;
        }
        if ekhnii.is_none() {
            ekhnii = Some(g);
        } else if tuvshin == 2 && ded.len() < DED_GARCHIG_MAX {
            ded.push(g);
        }
    }
    let mut s = ekhnii.unwrap_or_default().to_string();
    if !ded.is_empty() {
        s = format!("{s} — {}", ded.join("; "));
    }
    tovch(&s, GARCHIG_TEMDEGT)
}

fn doc_mur(repo: &Path, zam: &str, zaaval: bool) -> Option<String> {
    let buten = repo.join(zam);
    // Устгасан файл, repo-гоос гадагш заасан symlink-ийг алгасна
    let m = fs::symlink_metadata(&buten).ok().filter(|m| m.is_file())?;
    let mut b = Vec::new();
    fs::File::open(&buten).ok()?.take(EKHNII_BYTE).read_to_end(&mut b).ok()?;
    // UTF-16 файлын гарчиг уншигдахгүй — замыг нь л жагсаана
    let g = if b.contains(&0) {
        String::new()
    } else {
        garchguud(&String::from_utf8_lossy(&b))
    };
    let kb = m.len().div_ceil(1024);
    let tom = match (zaaval, kb > TOM_KB) {
        (true, true) => ", ЗААВАЛ УНШ — том тул хэсэгчлэн бүтнээр нь",
        (true, false) => ", ЗААВАЛ УНШ",
        (false, true) => ", том — Grep-ээр хай",
        (false, false) => "",
    };
    let g = if g.is_empty() { g } else { format!(": {g}") };
    Some(format!("- {zam} ({kb} KB{tom}){g}"))
}

async fn repo_docuud(ner: &str, zam: &str, zaaval: &[String]) -> Result<Vec<String>, String> {
    let s = git(
        zam,
        &["ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        Duration::from_secs(60),
    )
    .await?;
    let mut v: Vec<&str> = s.split('\0').filter(|z| doc_mun(z)).collect();
    // Заавал унших, дараа нь дээд түвшний doc эхэнд — хязгаарт тулбал гүн байрлалтай нь хасагдана
    v.sort_by_key(|z| (!zaaval_mun(zaaval, ner, z), z.matches('/').count(), *z));
    v.dedup();
    Ok(v.into_iter()
        .filter_map(|z| doc_mur(Path::new(zam), z, zaaval_mun(zaaval, ner, z)))
        .collect())
}

/// (prompt-д оруулах жагсаалт, анхааруулга). Жагсааж чадаагүй нь ажлыг зогсоохгүй ч
/// prompt, явцын логт хоёуланд нь ил харагдана.
pub async fn jagsaalt(repos: &[(String, String)], zaaval: &[String]) -> (String, Vec<String>) {
    let mut khesguud = Vec::new();
    let mut ankhaaruulga = Vec::new();
    for (ner, zam) in repos {
        let murnuud = match repo_docuud(ner, zam, zaaval).await {
            Ok(v) if v.is_empty() => "(doc алга)".to_string(),
            Ok(v) => {
                let iluu = v.len().saturating_sub(DOC_MAX);
                let mut s = v[..v.len() - iluu].join("\n");
                if iluu > 0 {
                    s.push_str(&format!("\n- … өөр {iluu} doc бий, Glob-оор хай"));
                }
                s
            }
            Err(e) => {
                ankhaaruulga.push(format!("⚠ {ner}: doc жагсааж чадсангүй: {}", tovch(&e, 300)));
                "(жагсааж чадсангүй — `**/*.md`-г Glob-оор хай)".to_string()
            }
        };
        khesguud.push(format!("### {ner} ({zam})\n{murnuud}"));
    }
    (khesguud.join("\n"), ankhaaruulga)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_yalgana() {
        for z in ["README.md", "docs/API.md", "utils/aiTuslakhModuluud/geree.md", "a/b.MDX"] {
            assert!(doc_mun(z), "{z}");
        }
        for z in ["CLAUDE.md", "app/CLAUDE.md", "SKILL.MD", ".claude/a.md", ".github/w/README.md", "node_modules/x/README.md", "a.js", ""] {
            assert!(!doc_mun(z), "{z}");
        }
    }

    #[test]
    fn zaaval_yalgana() {
        let z = vec!["turees/docs/".to_string(), String::new()];
        assert!(zaaval_mun(&z, "turees", "docs/API-MAP.md") && zaaval_mun(&z, "turees", "docs/superpowers/specs/a.md"));
        assert!(!zaaval_mun(&z, "turees", "README.md") && !zaaval_mun(&z, "turees", "docs2/a.md"));
        assert!(!zaaval_mun(&z, "tureesBack", "docs/API.md"));
    }

    #[test]
    fn garchig_unshina() {
        assert_eq!(
            garchguud("\u{feff}# Гэрээ\nтекст #биш\n```sh\n# тайлбар\n```\n## Үүсгэх\n### гүн\n## Цуцлах\n"),
            "Гэрээ — Үүсгэх; Цуцлах"
        );
        assert_eq!(garchguud("зүгээр текст\n#шошго"), "");
    }

    #[tokio::test]
    async fn repo_goos_jagsaalt_gargana() {
        let root = std::env::temp_dir().join(format!("rcn-doc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let repo = root.join("repo");
        fs::create_dir_all(repo.join("docs")).unwrap();
        fs::create_dir_all(repo.join("gadna")).unwrap();
        let o = std::process::Command::new("git").arg("-C").arg(&repo).args(["init", "-q"]).output().unwrap();
        assert!(o.status.success());
        fs::write(repo.join(".gitignore"), "gadna/\n").unwrap();
        fs::write(repo.join("gadna/x.md"), "# Ignore хийсэн").unwrap();
        fs::write(repo.join("CLAUDE.md"), "# C").unwrap();
        fs::write(repo.join("README.md"), [0xff, 0xfe, b'#', 0, b' ', 0, b'A', 0]).unwrap();
        fs::write(repo.join("docs/API.md"), format!("# API Map\nНУУЦ_АГУУЛГА\n{}", "x".repeat(30 * 1024))).unwrap();
        fs::write(repo.join("docs/Зогсоол.md"), "# Зогсоолын бүтэц").unwrap();

        let zam = repo.display().to_string();
        let baikhgui = root.join("baikhgui").display().to_string();
        let (s, a) = jagsaalt(&[("r".into(), zam.clone()), ("b".into(), baikhgui)], &[]).await;
        assert!(s.starts_with(&format!("### r ({zam})\n- README.md (1 KB)\n- docs/API.md (31 KB, том — Grep-ээр хай): API Map\n")), "{s}");
        assert!(s.contains("- docs/Зогсоол.md (1 KB): Зогсоолын бүтэц"), "{s}");
        assert!(!s.contains("НУУЦ_АГУУЛГА") && !s.contains("gadna") && !s.contains("CLAUDE.md"), "{s}");
        // Жагсааж чадаагүй repo нуугдахгүй
        assert!(s.contains("жагсааж чадсангүй") && a.len() == 1 && a[0].starts_with("⚠ b:"), "{s} {a:?}");

        for i in 0..DOC_MAX {
            fs::write(repo.join(format!("docs/n{i}.md")), "# n").unwrap();
        }
        let (s, _) = jagsaalt(&[("r".into(), zam.clone())], &[]).await;
        assert!(s.ends_with("- … өөр 3 doc бий, Glob-оор хай"), "{s}");
        assert!(!s.contains("ЗААВАЛ УНШ") && !s.contains("Зогсоол.md"), "{s}");

        // Заавал унших doc эхэнд гарч, хязгаарт хасагдахгүй
        let (s, _) = jagsaalt(&[("r".into(), zam)], &["r/docs/API.md".into(), "r/docs/Зогсоол.md".into()]).await;
        assert!(s.contains("- docs/API.md (31 KB, ЗААВАЛ УНШ — том тул хэсэгчлэн бүтнээр нь): API Map\n- docs/Зогсоол.md (1 KB, ЗААВАЛ УНШ): "), "{s}");
        let _ = fs::remove_dir_all(root);
    }

    /// Бодит repo дээр гаралтыг нүдээр харах: DOC_REPOS="turees=D:/Work/turees;..."
    #[tokio::test]
    #[ignore]
    async fn bodit_repo_jagsaalt() {
        let repos: Vec<(String, String)> = std::env::var("DOC_REPOS")
            .unwrap()
            .split(';')
            .filter_map(|r| r.split_once('='))
            .map(|(n, z)| (n.into(), z.into()))
            .collect();
        let (s, a) = jagsaalt(&repos, &crate::claude::ClaudeTokhirgoo::default().zaaval_doc).await;
        println!("{s}\n{a:?}\n{} byte", s.len());
    }
}
