//! Editor artifacts live in independent releases, never in the installer.
use super::{unsafe_node, Lang};
use infinite::distribution::{self, REPO};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};
const MAX: usize = 8 * 1024 * 1024;

#[derive(Debug)]
pub struct Entry {
    pub tag: String,
    pub asset: String,
    pub digest: String,
    pub size: usize,
    pub kind: String,
}
fn identity(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "code" => ("vsc", "infinite-language.vsix", "vsix"),
        "cursor" => ("cursor", "infinite-language.vsix", "vsix"),
        "codium" => ("vscodium", "infinite-language.vsix", "vsix"),
        "subl" => ("sublime", "Infinite.sublime-package", "zip"),
        "vim" => ("vim", "infinite-vim.zip", "zip"),
        "nvim" => ("nvim", "infinite-neovim.zip", "zip"),
        "emacs" => ("emacs", "infinite-mode.el", "single"),
        "notepad++" => ("notepadpp", "infinite-udl.xml", "single"),
        _ => return None,
    })
}
fn parse(text: &str) -> Result<BTreeMap<String, Entry>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("INFINITE-EXTENSIONS 1") {
        return Err("Unknown extension catalog format".into());
    }
    let mut result = BTreeMap::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, tag, asset, digest, size, kind] = fields.as_slice() else {
            return Err("Invalid extension catalog row".into());
        };
        let (prefix, expected_asset, expected_kind) =
            identity(id).ok_or("Unsupported extension identity")?;
        let version = tag
            .strip_prefix(prefix)
            .and_then(|v| v.strip_prefix('.'))
            .ok_or("Invalid extension release tag")?;
        if version.split('.').count() != 3
            || !version
                .split('.')
                .all(|v| !v.is_empty() && v.len() <= 8 && v.bytes().all(|b| b.is_ascii_digit()))
            || *asset != expected_asset
            || *kind != expected_kind
            || digest.len() != 64
            || !digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Invalid pinned extension identity/digest".into());
        }
        let size = size
            .parse::<usize>()
            .map_err(|_| "Invalid extension size")?;
        if size == 0 || size > MAX {
            return Err("Invalid extension size".into());
        }
        if result
            .insert(
                (*id).to_owned(),
                Entry {
                    tag: (*tag).into(),
                    asset: (*asset).into(),
                    digest: (*digest).into(),
                    size,
                    kind: (*kind).into(),
                },
            )
            .is_some()
        {
            return Err("Duplicate extension catalog identity".into());
        }
    }
    if result.len() != 8 {
        return Err("Incomplete extension catalog".into());
    }
    Ok(result)
}
pub fn registry(root: &Path) -> Result<BTreeMap<String, Entry>, String> {
    let path = root.join("Extension/REGISTRY.tsv");
    let data = distribution::read_bounded(&path, 32768)?;
    parse(std::str::from_utf8(&data).map_err(|e| e.to_string())?)
}
fn directory(path: &Path) -> Result<(), String> {
    if unsafe_node(path) {
        return Err("Linked extension directory".into());
    }
    if path.is_dir() {
        return Ok(());
    }
    fs::create_dir(path).map_err(|e| e.to_string())
}
fn verify(entry: &Entry, data: &[u8]) -> Result<(), String> {
    if data.len() != entry.size {
        return Err("Editor asset size mismatch".into());
    }
    distribution::check_digest(data, &entry.digest)
}
pub fn download(entry: &Entry, lang: Lang) -> Result<PathBuf, String> {
    let state = infinite::state::StatePaths::discover()?.initialize()?;
    let base = state.root.join("extension-downloads");
    directory(&base)?;
    let folder = base.join(&entry.tag);
    directory(&folder)?;
    let path = folder.join(&entry.asset);
    if fs::symlink_metadata(&path).is_ok() {
        let data = distribution::read_bounded(&path, MAX)?;
        verify(entry, &data)?;
        return Ok(path);
    }
    // Optional user-prepared cache uses the *same* release tag/asset/digest;
    // it cannot change the publisher, expected bytes or execution method.
    let data = if let Some(cache) = env::var_os("INFINITE_EXTENSION_CACHE_DIR") {
        let folder = PathBuf::from(cache).join(&entry.tag);
        if unsafe_node(&folder) {
            return Err("Linked extension cache directory".into());
        }
        distribution::read_bounded(&folder.join(&entry.asset), MAX)?
    } else {
        distribution::fetch(
            &format!("{REPO}/{}/{}", entry.tag, entry.asset),
            entry.size,
            loading(lang),
        )?
    };
    verify(entry, &data)?;
    distribution::write_new(&path, &data)?;
    Ok(path)
}
fn loading(lang: Lang) -> &'static str {
    [
        "Downloading editor extension",
        "Editor kengaytmasi yuklanmoqda",
        "Загрузка расширения",
        "正在下载编辑器扩展",
        "Descargando extensión",
        "एक्सटेंशन डाउनलोड हो रहा है",
        "جارٍ تنزيل إضافة المحرر",
        "Téléchargement de l’extension",
        "Baixando extensão",
        "Erweiterung wird geladen",
        "拡張機能をダウンロード中",
    ][lang]
}
pub fn manual_prompt(lang: Lang) -> &'static str {
    [
        "Download the editor syntax package? [y/N]",
        "Editor sintaksis paketi yuklansinmi? [ha/Yo‘q]",
        "Скачать пакет подсветки редактора? [да/Нет]",
        "下载编辑器语法包？[是/否]",
        "¿Descargar paquete de sintaxis? [sí/No]",
        "सिंटैक्स पैकेज डाउनलोड करें? [हाँ/नहीं]",
        "تنزيل حزمة الصيغة؟ [نعم/لا]",
        "Télécharger le paquet de syntaxe ? [oui/Non]",
        "Baixar o pacote de sintaxe? [sim/Não]",
        "Syntaxpaket herunterladen? [ja/Nein]",
        "構文パッケージをダウンロードしますか？[はい/いいえ]",
    ][lang]
}
pub fn manual_ready(lang: Lang) -> &'static str {
    [
        "Verified package downloaded; install using editor instructions",
        "Tekshirilgan paket yuklandi; editor yo‘riqnomasi bo‘yicha o‘rnating",
        "Проверенный пакет загружен; установите по инструкции редактора",
        "已下载并验证，请按编辑器说明安装",
        "Paquete verificado; instale según las instrucciones",
        "सत्यापित पैकेज डाउनलोड हुआ; निर्देश से स्थापित करें",
        "تم تنزيل الحزمة والتحقق منها؛ ثبّتها وفق تعليمات المحرر",
        "Paquet vérifié téléchargé ; installez selon le guide",
        "Pacote verificado baixado; instale conforme as instruções",
        "Paket verifiziert; anhand der Editor-Anleitung installieren",
        "検証済みパッケージを取得しました。エディターの手順で導入してください",
    ][lang]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_untrusted_path_and_wrong_digest() {
        assert!(parse("INFINITE-EXTENSIONS 1\ncode\tvsc.0.2.2\t../x\tbad\t1\tvsix\n").is_err());
        let entry = Entry {
            tag: "vsc.0.2.2".into(),
            asset: "infinite-language.vsix".into(),
            digest: "0".repeat(64),
            size: 1,
            kind: "vsix".into(),
        };
        assert!(verify(&entry, b"x").is_err());
        assert!(verify(&entry, b"xx").is_err());
    }
}
