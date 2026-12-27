//! Help > Report a Bug. A test binary of its own: the page is one switch for the whole process.

use craft_menu::CommandRef;
use pdfcraft_ui_egui::PdfCraftApp;

#[test]
fn the_menu_opens_the_page_and_no_command_runs_behind_it() {
    let mut app = PdfCraftApp::new();
    let ctx = egui::Context::default();
    let cmd = |id: &str| CommandRef::new(id);
    assert!(app.menu_state(&ctx, &cmd("file.open")).enabled);
    app.run_menu_command(&ctx, &cmd("help.report_bug"));
    assert!(craft_publik::report::is_open());
    let on = |id: &str| app.menu_state(&ctx, &cmd(id)).enabled;
    assert_eq!(["file.open", "edit.cut", "edit.copy", "edit.paste", "edit.select_all"].map(on), [false, true, true, true, true]);
}
