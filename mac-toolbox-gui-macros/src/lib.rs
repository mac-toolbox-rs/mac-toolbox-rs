//! The macros of `mac-toolbox-gui`.
//!
//! - `#[window(id = 128, title = "...")]` on an `impl` block with a `ui` function,
//!   written as for egui: lays the widgets out at compile time, writes them to
//!   `DLOG`, `DITL` and `CNTL` resources, and leaves in the program each
//!   widget's item number and the value it is about.
//! - `#[menu_bar]` on the `menus` function of an application: the same for
//!   `MENU` and `MBAR` resources.
//! - `p_rsrc!("text")`: text kept in a `STR ` resource and named by its ID.
//!
//! Use them through `mac_toolbox_gui`, which re-exports them: what they write
//! calls into that crate.
//!
//! The resource layouts are those of `mac-toolbox-rsrc-macros`: this crate
//! compiles the same three source files (a proc-macro crate cannot export
//! functions), so there is one encoder for both.
use proc_macro::TokenStream;
use quote::quote;
use std::sync::Mutex;
use syn::LitStr;

#[allow(dead_code)]
#[path = "../../mac-toolbox-rsrc-macros/src/encode.rs"]
mod encode;
#[allow(dead_code)]
#[path = "../../mac-toolbox-rsrc-macros/src/macroman.rs"]
mod macroman;
#[allow(dead_code)]
#[path = "../../mac-toolbox-rsrc-macros/src/registry.rs"]
mod registry;
mod chicago;
mod window;

/// `#[window(id = 128, title = "...", at = (left, top), modal)]` on the `impl`
/// block that holds a window's `ui` function.
#[proc_macro_attribute]
pub fn window(attr: TokenStream, item: TokenStream) -> TokenStream {
    window::window(attr.into(), item.into()).unwrap_or_else(|e| e.to_compile_error()).into()
}

/// `#[menu_bar]` on the `menus` function of an application.
#[proc_macro_attribute]
pub fn menu_bar(_attr: TokenStream, item: TokenStream) -> TokenStream {
    window::menu_bar(item.into()).unwrap_or_else(|e| e.to_compile_error()).into()
}

/// The first `STR ` ID that `p_rsrc!` hands out. The IDs are counted for each
/// crate on its own, so the strings of two crates of one program would collide:
/// use `p_rsrc!` in the application's crate.
const FIRST_STRING: i16 = 20000;
/// The strings of the crate being compiled, in the order they were first seen.
static STRINGS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// `p_rsrc!("text")`: text that is kept in the resource fork (a purgeable
/// `STR ` resource) and not in the program. The value is a `Words`: the
/// resource's ID, two bytes. The same text used twice is one resource.
#[proc_macro]
pub fn p_rsrc(input: TokenStream) -> TokenStream {
    let lit = syn::parse_macro_input!(input as LitStr);
    let text = lit.value();
    let fail = |message: String| syn::Error::new_spanned(&lit, message).to_compile_error().into();
    let data = match encode::string(&text) {
        Ok(data) => data,
        Err(message) => return fail(message),
    };
    let (id, new) = {
        let mut seen = STRINGS.lock().unwrap();
        let (index, new) = match seen.iter().position(|s| *s == text) {
            Some(index) => (index, false),
            None => { seen.push(text.clone()); (seen.len() - 1, true) }
        };
        if index > (i16::MAX - FIRST_STRING) as usize {
            return fail("too many strings".to_string());
        }
        (FIRST_STRING + index as i16, new)
    };
    let resource = if new {
        let meta = registry::ResMeta { name: None, attrs: 0x20 };
        let defined = registry::define("STR ", id, &meta, &data, Vec::new());
        let embedded = registry::take_embedded();
        if let Err(message) = defined { return fail(message) }
        embedded
    } else {
        quote!()
    };
    // The text itself is only kept by the pretend Toolbox of the development computer.
    quote!({
        #resource
        ::mac_toolbox_gui::Words::new(#id, #lit)
    }).into()
}

/// The resources `mac-toolbox-gui` brings with it: the alert of `ui.alert`
/// (`ALRT` and `DITL` 20000: the text and OK) and that of `ui.confirm` (20001:
/// the text, OK and Cancel). The text is the `^0` of `ParamText`.
#[doc(hidden)]
#[proc_macro]
pub fn stock_resources(_input: TokenStream) -> TokenStream {
    use encode::{AlertStage, DialogItem, ItemKind};
    let text = DialogItem { bounds: [10, 62, 62, 330], kind: ItemKind::StaticText("^0".into()), enabled: false };
    let button = |left: i16, title: &str| DialogItem { bounds: [76, left, 96, left + 70], kind: ItemKind::Button(title.into()), enabled: true };
    let meta = registry::ResMeta { name: None, attrs: 0x20 };
    let defined = (|| -> Result<(), String> {
        for (id, items) in [(20000, vec![button(260, "OK"), text.clone()]), (20001, vec![button(260, "OK"), button(170, "Cancel"), text.clone()])] {
            registry::define("ALRT", id, &meta, &encode::alrt([60, 86, 170, 426], id, [AlertStage::SILENT; 4], 0), Vec::new())?;
            registry::define("DITL", id, &meta, &encode::ditl(&items)?, Vec::new())?;
        }
        Ok(())
    })();
    let embedded = registry::take_embedded();
    match defined {
        Ok(()) => embedded.into(),
        Err(message) => syn::Error::new(proc_macro2::Span::call_site(), message).to_compile_error().into(),
    }
}
