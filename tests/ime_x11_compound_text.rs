//! X11 中文输入回归测试：XIM 提交的 COMPOUND_TEXT 必须能解码成 UTF-8。
//!
//! 背景（崩溃链）：
//! 1. 用户用 fcitx 在输入框里打汉字，fcitx 通过 XIM 的 `Commit` 请求下发文本；
//! 2. 文本是 COMPOUND_TEXT，中文部分用 ISO-2022-CN（GB2312）编码，
//!    形如 `ESC $ ( A` + 7 位 GB2312 字节；
//! 3. zed-xim 调用 `xim_ctext::compound_text_to_utf8(...).expect("Encoding Error")`
//!    （见 zed-xim-0.4.0-zed/src/client.rs:190）；
//! 4. 旧版 xim-ctext 0.3.0 把 CN 分支写成 `Err(UnsupportedEncoding)`，
//!    于是 expect 触发 panic，release 下 `panic = "abort"`，整个进程退出。
//!
//! 修复方式：用 xim-ctext 0.5.0 的解码实现替换（根目录 Cargo.toml 的
//! `[patch.crates-io]`）。下面的字节序列取自 fcitx 实际下发的格式。

/// "很高兴认识你"：`ESC $ ( A` + 7 位 GB2312
#[test]
fn gb2312_pure_chinese_decodes() {
    const COMPOUND: &[u8] = &[
        0x1b, 0x24, 0x28, 0x41, 0x3a, 0x5c, 0x38, 0x5f, 0x50, 0x4b, 0x48, 0x4f, 0x4a, 0x36,
        0x44, 0x63,
    ];
    assert_eq!(
        xim_ctext::compound_text_to_utf8(COMPOUND).expect("中文 COMPOUND_TEXT 必须能解码"),
        "很高兴认识你"
    );
}

/// 中文与 ASCII 混排（fcitx 会插入 `ESC ( B` 切回 ASCII），不能把转义序列漏进结果
#[test]
fn gb2312_mixed_with_ascii_decodes() {
    const COMPOUND: &[u8] = &[
        b'2', b'0', b'2', b'6', // 2026
        0x1b, 0x24, 0x28, 0x41, 0x44, 0x6a, // 年
        0x1b, 0x28, 0x42, b'0', b'7', // 07
        0x1b, 0x24, 0x28, 0x41, 0x54, 0x42, // 月
        0x1b, 0x28, 0x42, b'1', b'6', // 16
        0x1b, 0x24, 0x28, 0x41, 0x48, 0x55, // 日
    ];
    assert_eq!(
        xim_ctext::compound_text_to_utf8(COMPOUND).expect("中英混排 COMPOUND_TEXT 必须能解码"),
        "2026年07月16日"
    );
}

/// UTF-8 模式的 COMPOUND_TEXT（ibus 等其他输入法会走这条路径）保持原有行为
#[test]
fn utf8_compound_text_still_decodes() {
    const COMPOUND: &[u8] = &[
        0x1b, 0x25, 0x47, 0xe4, 0xb8, 0xad, 0xe6, 0x96, 0x87, 0x1b, 0x25, 0x40,
    ];
    assert_eq!(
        xim_ctext::compound_text_to_utf8(COMPOUND).expect("UTF-8 COMPOUND_TEXT 必须能解码"),
        "中文"
    );
}
