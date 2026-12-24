//! Host-owned interface language. Editors receive a projection, never a preference of their own.
use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiLanguage {
    #[serde(rename = "zh-hans")]
    ZhHans,
    #[serde(rename = "id")]
    Id,
    #[default]
    #[serde(rename = "en", other)]
    En,
}
impl UiLanguage {
    pub const ALL: [Self; 2] = [Self::En, Self::Id];
    pub fn code(self) -> &'static str {
        match self {
            Self::ZhHans => "zh-hans",
            Self::Id => "id",
            Self::En => "en",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::ZhHans => "简体中文",
            Self::Id => "Bahasa Indonesia",
            Self::En => "English",
        }
    }
    /// Parse the two selectable languages plus the legacy Chinese code for migration.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "zh" | "zh-hans" | "zh-cn" | "zh-sg" => Some(Self::ZhHans),
            "id" | "id-id" => Some(Self::Id),
            "en" | "en-us" | "en-gb" => Some(Self::En),
            _ => None,
        }
    }
    /// The embedded editor engines currently ship English and Chinese UI catalogs.
    /// Indonesian is used by the shared shell and falls back to English inside those engines.
    pub fn editor_code(self) -> &'static str {
        match self {
            Self::Id => "en",
            Self::En => "en",
            Self::ZhHans => "zh-hans",
        }
    }
}
// A render-thread projection for callbacks that do not receive the app (toolbars/native menus).
// Only the shared shell publishes it; it is never persisted or restored with a document's Memory.
thread_local! { static CURRENT: Cell<UiLanguage> = const { Cell::new(UiLanguage::En) }; }
pub fn set_current(language: UiLanguage) {
    CURRENT.set(language);
}
pub fn current() -> UiLanguage {
    CURRENT.get()
}
pub fn tr(text: &str) -> &str {
    match current() {
        UiLanguage::ZhHans => return text,
        UiLanguage::Id => return tr_id(text),
        UiLanguage::En => {}
    }
    match text {
        "文件" => "File",
        "新建" => "New",
        "打开" => "Open",
        "保存" => "Save",
        "另存为" => "Save As",
        "导出 PDF" => "Export PDF",
        "打印" => "Print",
        "关闭" => "Close",
        "设置" => "Settings",
        "关于" => "About",
        "退出" => "Quit",
        "打开 (⌘O)" => "Open (⌘O)",
        "保存 (⌘S)" => "Save (⌘S)",
        "打印 (⌘P)" => "Print (⌘P)",
        "撤销 (⌘Z)" => "Undo (⌘Z)",
        "重做 (⇧⌘Z)" => "Redo (⇧⌘Z)",
        "退出 Weave Office" => "Quit Weave Office",
        "剪切" => "Cut",
        "复制" => "Copy",
        "粘贴" => "Paste",
        "全选" => "Select All",
        "编辑" => "Edit",
        "最小化窗口" => "Minimize window",
        "还原窗口" => "Restore window",
        "最大化窗口" => "Maximize window",
        "关闭窗口" => "Close window",
        "导出 PDF 副本" => "Export PDF Copy",
        "选择文件" => "Choose File",
        "保存文件" => "Save File",
        "选择文件夹" => "Choose Folder",
        "打开文件" => "Open File",
        "无法打开文件" => "Could not open file",
        "办公文件" => "Office files",
        "关闭其他标签" => "Close Other Tabs",
        "关闭标签" => "Close Tab",
        "新建文件" => "New File",
        "最近文件" => "Recent Files",
        "打开或新建文件，开始办公" => "Open or create a file to get started",
        "外观" => "Appearance",
        "浅色" => "Light",
        "深色" => "Dark",
        "跟随系统" => "System",
        "界面缩放" => "Interface scale",
        "关于 Weave Office" => "About Weave Office",
        "文字 · 表格 · 演示 · PDF" => "Documents · Spreadsheets · Presentations · PDF",
        "编辑引擎基于 WordCraft、GridCraft、DeckCraft 和 PdfCraft。" => {
            "Powered by WordCraft, GridCraft, DeckCraft and PdfCraft."
        }
        "操作未完成" => "Action could not be completed",
        "确定" => "OK",
        "保存更改？" => "Save changes?",
        "恢复未保存的文档？" => "Recover unsaved documents?",
        "Weave Office 上次没有正常退出。以下文档有自动保存的副本：" => {
            "Weave Office did not quit normally last time. These documents have automatically saved copies:"
        }
        "恢复" => "Recover",
        "不恢复" => "Don’t Recover",
        "无法恢复 {title}：{error}" => "Could not recover {title}: {error}",
        "不保存" => "Don’t Save",
        "取消" => "Cancel",
        "文字文档" => "Document",
        "文字" => "Document",
        "Office 文档" => "Office documents",
        "电子表格" => "Spreadsheet",
        "演示文稿" => "Presentation",
        "文档" => "Document",
        "表格" => "Spreadsheet",
        "演示" => "Presentation",
        "正在读取打印机…" => "Finding printers…",
        "暂无可用打印机" => "No printers available",
        "份数" => "Copies",
        "双面打印（长边翻转）" => "Print on both sides (long edge)",
        "正在提交打印任务…" => "Submitting print job…",
        "已提交到打印队列" => "Sent to print queue",
        "常规" => "General",
        "语言" => "Language",
        "界面语言" => "Interface language",
        "应用于所有文档窗口，不改变文档校对语言。" => {
            "Applies to all document windows. Document proofing languages stay unchanged."
        }
        "校对语言" => "Proofing language",
        "无法读取系统打印机" => "Could not read system printers",
        "打印任务未返回结果" => "The print job did not return a result",
        "“{title}”有未保存的修改。" => "“{title}” has unsaved changes.",
        "关闭 {title}" => "Close {title}",
        "{kind}图标" => "{kind} icon",
        "未命名{kind}{number}" => "Untitled {kind} {number}",
        "再次选择…" => "Choose Again…",
        "选择导出文件夹" => "Choose Export Folder",
        "导出演示" => "Export Presentation",
        "选择图片" => "Choose Image",
        "图片" => "Images",
        "{extension} 文件" => "{extension} files",
        "{stem}-导出.pdf" => "{stem}-export.pdf",
        "笔记" => "Note",
        "文本" => "Text",
        "文本与网页" => "Text & web",
        "代码与数据" => "Code & data",
        "纯文本" => "Plain Text",
        "富文本" => "Rich Text",
        _ => text,
    }
}


/// Indonesian translations for the shared Weave Office shell.
fn tr_id(text: &str) -> &str {
    match text {
        "文件" => "Berkas", "新建" => "Baru", "打开" => "Buka", "保存" => "Simpan",
        "另存为" => "Simpan Sebagai", "导出 PDF" => "Ekspor PDF", "打印" => "Cetak",
        "关闭" => "Tutup", "设置" => "Pengaturan", "关于" => "Tentang", "退出" => "Keluar",
        "打开 (⌘O)" => "Buka (⌘O)", "保存 (⌘S)" => "Simpan (⌘S)", "打印 (⌘P)" => "Cetak (⌘P)",
        "撤销 (⌘Z)" => "Urungkan (⌘Z)", "重做 (⇧⌘Z)" => "Ulangi (⇧⌘Z)",
        "退出 Weave Office" => "Keluar dari Weave Office",
        "剪切" => "Potong", "复制" => "Salin", "粘贴" => "Tempel", "全选" => "Pilih Semua",
        "编辑" => "Edit", "最小化窗口" => "Minimalkan Jendela", "还原窗口" => "Pulihkan Jendela",
        "最大化窗口" => "Maksimalkan Jendela", "关闭窗口" => "Tutup Jendela",
        "导出 PDF 副本" => "Ekspor Salinan PDF", "选择文件" => "Pilih Berkas",
        "保存文件" => "Simpan Berkas", "选择文件夹" => "Pilih Folder", "打开文件" => "Buka Berkas",
        "无法打开文件" => "Berkas Tidak Dapat Dibuka", "办公文件" => "Berkas Office",
        "关闭其他标签" => "Tutup Tab Lain", "关闭标签" => "Tutup Tab", "新建文件" => "Berkas Baru",
        "最近文件" => "Berkas Terbaru", "打开或新建文件，开始办公" => "Buka atau buat berkas untuk mulai bekerja",
        "外观" => "Tampilan", "浅色" => "Terang", "深色" => "Gelap", "跟随系统" => "Ikuti Sistem",
        "界面缩放" => "Skala Antarmuka", "关于 Weave Office" => "Tentang Weave Office",
        "文字 · 表格 · 演示 · PDF" => "Dokumen · Spreadsheet · Presentasi · PDF",
        "编辑引擎基于 WordCraft、GridCraft、DeckCraft 和 PdfCraft。" => "Didukung oleh WordCraft, GridCraft, DeckCraft, dan PdfCraft.",
        "操作未完成" => "Tindakan Tidak Dapat Diselesaikan", "确定" => "OK",
        "保存更改？" => "Simpan Perubahan?", "恢复未保存的文档？" => "Pulihkan Dokumen yang Belum Disimpan?",
        "Weave Office 上次没有正常退出。以下文档有自动保存的副本：" => "Weave Office sebelumnya tidak ditutup dengan benar. Dokumen berikut memiliki salinan tersimpan otomatis:",
        "恢复" => "Pulihkan", "不恢复" => "Jangan Pulihkan",
        "无法恢复 {title}：{error}" => "Tidak dapat memulihkan {title}: {error}",
        "不保存" => "Jangan Simpan", "取消" => "Batal", "文字文档" => "Dokumen",
        "文字" => "Dokumen", "Office 文档" => "Dokumen Office", "电子表格" => "Spreadsheet",
        "演示文稿" => "Presentasi", "文档" => "Dokumen", "表格" => "Tabel", "演示" => "Presentasi",
        "正在读取打印机…" => "Mencari printer…", "暂无可用打印机" => "Tidak Ada Printer yang Tersedia",
        "份数" => "Jumlah Salinan", "双面打印（长边翻转）" => "Cetak Dua Sisi (Balik Sisi Panjang)",
        "正在提交打印任务…" => "Mengirim tugas cetak…", "已提交到打印队列" => "Dikirim ke antrean cetak",
        "常规" => "Umum", "语言" => "Bahasa", "界面语言" => "Bahasa Antarmuka",
        "应用于所有文档窗口，不改变文档校对语言。" => "Berlaku untuk semua jendela dokumen. Tidak mengubah bahasa pemeriksaan dokumen.",
        "校对语言" => "Bahasa Pemeriksaan", "无法读取系统打印机" => "Tidak dapat membaca printer sistem",
        "打印任务未返回结果" => "Tugas cetak tidak memberikan hasil", "“{title}”有未保存的修改。" => "“{title}” memiliki perubahan yang belum disimpan.",
        "关闭 {title}" => "Tutup {title}", "{kind}图标" => "Ikon {kind}",
        "未命名{kind}{number}" => "{kind} Tanpa Nama {number}", "再次选择…" => "Pilih Lagi…",
        "选择导出文件夹" => "Pilih Folder Ekspor", "导出演示" => "Ekspor Presentasi",
        "选择图片" => "Pilih Gambar", "图片" => "Gambar", "{extension} 文件" => "Berkas {extension}",
        "{stem}-导出.pdf" => "{stem}-ekspor.pdf", "笔记" => "Catatan", "文本" => "Teks",
        "文本与网页" => "Teks & Web", "代码与数据" => "Kode & Data", "纯文本" => "Teks Biasa",
        "富文本" => "Teks Kaya",
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_the_default_and_indonesian_is_selectable() {
        assert_eq!(UiLanguage::default(), UiLanguage::En);
        assert_eq!(UiLanguage::ALL, [UiLanguage::En, UiLanguage::Id]);
        assert_eq!(UiLanguage::parse("id-ID"), Some(UiLanguage::Id));
        assert_eq!(UiLanguage::parse("en"), Some(UiLanguage::En));
        assert_eq!(UiLanguage::Id.editor_code(), "en");
    }

    #[test]
    fn indonesian_shell_labels_are_translated() {
        set_current(UiLanguage::Id);
        assert_eq!(tr("文件"), "Berkas");
        assert_eq!(tr("界面语言"), "Bahasa Antarmuka");
        set_current(UiLanguage::En);
        assert_eq!(tr("文件"), "File");
    }
}
