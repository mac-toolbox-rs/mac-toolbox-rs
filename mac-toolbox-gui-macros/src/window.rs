//! `#[window]` and `#[menu_bar]`: functions written as for egui, read at compile
//! time for their fixed parts.
//!
//! `#[window]` goes on an `impl` block whose `ui` function describes the window.
//! Every widget in it (and in the block's other functions, where `ui` calls
//! them) is laid out here and written to a `DLOG`, a `DITL` and `CNTL`s. What is
//! left of each call in the program is its item's number and the value it is
//! about. The function then runs once per event: a click is acted on where its
//! widget is written, and what the items show is brought up to date at the end.
use proc_macro2::TokenStream;
use quote::{format_ident, quote, ToTokens};
use std::collections::{HashMap, HashSet};
use syn::visit_mut::{self, VisitMut};
use syn::{parse_quote, Expr, ExprLit, ImplItem, ImplItemFn, ItemImpl, Lit, LitStr, Pat, Stmt};

use crate::{encode, registry};

/// The bytes of a resource as a constant, for the pretend Toolbox of the
/// development computer: the IDs that come from constants are written in by rustc.
fn patched(bytes: &[u8], patches: &[registry::Patch]) -> syn::Result<TokenStream> {
    let (len, literal) = (bytes.len(), proc_macro2::Literal::byte_string(bytes));
    let mut writes = TokenStream::new();
    for patch in patches {
        let expr: TokenStream = patch.expr.parse().map_err(|e| syn::Error::new(proc_macro2::Span::call_site(), format!("cannot read `{}`: {e}", patch.expr)))?;
        let (high, low) = (patch.offset, patch.offset + 1);
        writes.extend(quote! { let id: i16 = #expr; bytes[#high] = (id >> 8) as u8; bytes[#low] = id as u8; });
    }
    Ok(quote!({
        const BYTES: [u8; #len] = { #[allow(unused_mut)] let mut bytes = *#literal; #writes bytes };
        &BYTES
    }))
}

const PAD: i16 = 12;
const GAP: i16 = 8;
/// What `HideDialogItem` adds to an item's left and right to take it off the screen.
const HIDDEN: i16 = 16384;

enum Kind {
    /// Button 4, check box 5, radio button 6, fixed text 8, text field 16.
    Text(u8, String),
    /// A picture named by a constant.
    Picture(TokenStream),
    /// A picture the program chooses.
    AnyPicture,
    /// An area the program draws.
    Area,
    /// A scroll bar.
    Slider(i16, i16),
}
struct Leaf { number: usize, kind: Kind, w: i16, h: i16, hidden: bool }
enum Node { Leaf(Leaf), Row(Vec<Node>), Column(Vec<Node>), Stack(Vec<Node>) }

fn is_ui(e: &Expr) -> bool { matches!(e, Expr::Path(p) if p.path.is_ident("ui")) }
fn is_self(e: &Expr) -> bool { matches!(e, Expr::Path(p) if p.path.is_ident("self")) }
fn unwrapped(e: &Expr) -> &Expr {
    match e { Expr::Paren(p) => unwrapped(&p.expr), Expr::Group(g) => unwrapped(&g.expr), _ => e }
}
fn literal(e: &Expr) -> Option<String> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = unwrapped(e) { Some(s.value()) } else { None }
}
fn integer(e: &Expr) -> Option<i64> {
    if let Expr::Lit(ExprLit { lit: Lit::Int(n), .. }) = unwrapped(e) { n.base10_parse().ok() } else { None }
}
/// `[width, height]`.
fn size_of(e: &Expr) -> Option<(i16, i16)> {
    let Expr::Array(a) = unwrapped(e) else { return None };
    match a.elems.iter().collect::<Vec<_>>().as_slice() {
        [w, h] => Some((integer(w)? as i16, integer(h)? as i16)),
        _ => None,
    }
}
/// `Name::new(args)`.
fn made<'a>(e: &'a Expr, name: &str) -> Option<Vec<&'a Expr>> {
    let Expr::Call(call) = unwrapped(e) else { return None };
    let Expr::Path(p) = &*call.func else { return None };
    let segments: Vec<_> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
    if segments == [name, "new"] { Some(call.args.iter().collect()) } else { None }
}
struct ButtonSpec { title: String, default: bool, shortcut: Option<char> }
/// `Button::new("title")`, with `.default()` or `.shortcut('N')` after it.
fn button_spec(e: &Expr) -> Option<ButtonSpec> {
    if let Expr::MethodCall(call) = unwrapped(e) {
        let mut spec = button_spec(&call.receiver)?;
        match (call.method.to_string().as_str(), call.args.iter().collect::<Vec<_>>().as_slice()) {
            ("default", []) => spec.default = true,
            ("shortcut", [Expr::Lit(ExprLit { lit: Lit::Char(c), .. })]) => spec.shortcut = Some(c.value()),
            _ => return None,
        }
        return Some(spec);
    }
    match made(e, "Button")?.as_slice() {
        [title] => Some(ButtonSpec { title: literal(title)?, default: false, shortcut: None }),
        _ => None,
    }
}
/// Text width in the system font, with a pixel to spare each side: a text
/// item that is exactly as wide as its text can lose its last character.
fn width(text: &str) -> i16 { crate::chicago::width(text) + 2 }
fn mentions_self(e: &Expr) -> bool {
    fn any(tokens: TokenStream) -> bool {
        tokens.into_iter().any(|t| match t {
            proc_macro2::TokenTree::Ident(i) => i == "self",
            proc_macro2::TokenTree::Group(g) => any(g.stream()),
            _ => false,
        })
    }
    any(e.to_token_stream())
}

/// Puts the arguments of a call in place of the called function's parameters.
struct Substitute(HashMap<String, Expr>);
impl VisitMut for Substitute {
    fn visit_expr_mut(&mut self, e: &mut Expr) {
        if let Expr::Path(p) = e {
            if let Some(ident) = p.path.get_ident() {
                if let Some(argument) = self.0.get(&ident.to_string()) {
                    *e = match argument {
                        Expr::Lit(_) | Expr::Path(_) | Expr::Field(_) | Expr::Paren(_) => argument.clone(),
                        other => parse_quote!((#other)),
                    };
                    return;
                }
            }
        }
        visit_mut::visit_expr_mut(self, e);
    }
}

/// A radio button: its show's number, its item, where what it shows is kept, and the value and choice it was given.
struct Radio { show: usize, item: i16, slot: syn::Index, place: Option<String>, value: Expr, choice: Expr }

struct Reader {
    /// The block's functions, by name.
    methods: HashMap<String, ImplItemFn>,
    /// Those that became part of `ui`.
    used: HashSet<String>,
    /// The rows and columns being filled, innermost last.
    open: Vec<Vec<Node>>,
    /// What goes at the end of `ui`, by `match` arm, innermost last.
    shows: Vec<Vec<Stmt>>,
    /// The default button of each of those.
    defaults: Vec<Option<Expr>>,
    /// The type and starting value of what each item last showed.
    slots: Vec<(TokenStream, TokenStream)>,
    items: usize,
    arms: usize,
    /// Where a widget cannot be: the reasons, innermost last.
    forbid: Vec<&'static str>,
    depth: usize,
    /// The areas the program draws, each named by a constant made after layout.
    areas: Vec<(syn::Ident, usize)>,
    /// A default button outside any `match` is item 1, as the Dialog Manager expects
    /// (Return presses item 1 of a modal dialog). Known from a first reading.
    reserve_default: bool,
    top_default: bool,
    /// The user items that outline default buttons: (its number, the button's, hidden).
    outlines: Vec<(usize, usize, bool)>,
    /// The first text field outside any `match`: it starts out selected.
    first_field: i16,
    /// For each guarded show, the fields it reads (if that can be told).
    guards: Vec<Option<Vec<String>>>,
    /// The code of each widget that changes its own value: its item and the field.
    handlers: HashMap<String, (i16, Option<String>, Option<usize>)>,
    radios: Vec<Radio>,
    /// Text fields: the number of its show, its item, its field, and the statement that fetches its text.
    fields: Vec<(usize, i16, Option<String>, Stmt)>,
    error: Option<syn::Error>,
}

impl Reader {
    fn fail(&mut self, at: &dyn ToTokens, message: impl std::fmt::Display) {
        if self.error.is_none() { self.error = Some(syn::Error::new_spanned(at, message)) }
    }
    /// A new item. Returns its number, as the Dialog Manager counts (from 1).
    fn add(&mut self, at: &dyn ToTokens, kind: Kind, w: i16, h: i16) -> i16 { self.add_as(at, kind, w, h, None) }
    fn add_as(&mut self, at: &dyn ToTokens, kind: Kind, w: i16, h: i16, fixed: Option<usize>) -> i16 {
        if let Some(place) = self.forbid.last().copied() {
            self.fail(at, format!("a widget cannot be inside {place}: the window is laid out at compile time. Put it in an arm of a `match` to have it come and go"));
        }
        let number = match fixed {
            Some(number) => number,
            None => { self.items += 1; self.items - 1 }
        };
        let hidden = self.arms > 0;
        self.open.last_mut().unwrap().push(Node::Leaf(Leaf { number, kind, w, h, hidden }));
        number as i16 + 1
    }
    /// A place to remember what an item shows.
    fn slot(&mut self, ty: TokenStream, start: TokenStream) -> syn::Index {
        self.slots.push((ty, start));
        syn::Index::from(self.slots.len() - 1)
    }
    fn show(&mut self, statement: Stmt) { self.shows.last_mut().unwrap().push(statement) }
    /// The name of a test that says a click cannot have changed what `on` reads.
    fn guard(&mut self, on: &Expr) -> syn::Ident {
        let mut fields = Vec::new();
        let known = reads(on, &mut fields);
        self.guards.push(if known { Some(fields) } else { None });
        format_ident!("__skip_{}", self.guards.len() - 1)
    }
    /// A show that depends on the one expression `on`. Returns its number.
    fn show_of(&mut self, on: &Expr, statement: Stmt) -> usize {
        let skip = self.guard(on);
        self.show(parse_quote!(if !#skip(ui.hit) { #statement }));
        self.guards.len() - 1
    }
    /// What a widget does to its own value when it is used. `own` is the show of
    /// that same widget, if the widget's own code leaves it showing the new value.
    fn handler(&mut self, item: i16, value: &Expr, own: Option<usize>, handler: Expr) -> Expr {
        self.handlers.insert(handler.to_token_stream().to_string(), (item, place_of(value), own));
        handler
    }

    /// `ui.label(..)`, or a `Label` given a size.
    fn label(&mut self, at: &dyn ToTokens, text: &Expr, size: Option<(i16, i16)>) -> Expr {
        match literal(text) {
            // Fixed text is all resource: nothing is left in the program.
            Some(s) => {
                let (w, h) = size.unwrap_or((width(&s), 16));
                self.add(at, Kind::Text(0x88, s), w, h);
            }
            None => {
                let (w, h) = size.unwrap_or((48, 16));
                let n = self.add(at, Kind::Text(0x88, String::new()), w, h);
                let k = self.slot(quote!(i32), quote!(i32::MIN));
                self.show_of(text, parse_quote!(::mac_toolbox_gui::__rt::show_label(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #text);));
            }
        }
        parse_quote!(())
    }
    fn button(&mut self, at: &dyn ToTokens, spec: ButtonSpec, size: Option<(i16, i16)>, enabled: Option<&Expr>) -> Expr {
        let (w, h) = size.unwrap_or(((width(&spec.title) + 24).max(60), 20));
        let first = spec.default && self.arms == 0;
        self.top_default |= first;
        let n = self.add_as(at, Kind::Text(4, spec.title), w, h, if first && self.reserve_default { Some(0) } else { None });
        if spec.default {
            *self.defaults.last_mut().unwrap() = Some(parse_quote!(#n));
            self.outlines.push((self.items, n as usize - 1, self.arms > 0));
            self.items += 1;
        }
        if let Some(enabled) = enabled {
            let k = self.slot(quote!(bool), quote!(true));
            self.show_of(enabled, parse_quote!(::mac_toolbox_gui::__rt::show_enabled(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #enabled);));
        }
        parse_quote!(ui.button(#n))
    }
    /// `ui.add(..)`, `ui.add_sized([w, h], ..)` and `ui.add_enabled(on, ..)`.
    fn added(&mut self, at: &Expr, widget: &Expr, size: Option<(i16, i16)>, enabled: Option<&Expr>) -> Option<Expr> {
        if let Some(spec) = button_spec(widget) {
            return Some(self.button(at, spec, size, enabled));
        }
        if enabled.is_some() {
            self.fail(widget, "only a `Button` can be dimmed");
            return None;
        }
        if let Some(Expr::Call(call)) = Some(unwrapped(widget)) {
            if let Expr::Path(p) = &*call.func {
                let segments: Vec<_> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                if segments == ["TextEdit", "singleline"] {
                    if let [value] = call.args.iter().collect::<Vec<_>>().as_slice() {
                        return Some(self.field(at, value, size.unwrap_or((160, 16))));
                    }
                }
            }
        }
        if let Some(args) = made(widget, "Label") {
            if let [text] = args.as_slice() { return Some(self.label(at, text, size)) }
        }
        if let Some(args) = made(widget, "Image") {
            if let ([picture], Some((w, h))) = (args.as_slice(), size) {
                if mentions_self(picture) {
                    let n = self.add(at, Kind::AnyPicture, w, h);
                    let k = self.slot(quote!(i16), quote!(0));
                    self.show_of(picture, parse_quote!(::mac_toolbox_gui::__rt::show_picture(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #picture);));
                } else {
                    self.add(at, Kind::Picture(picture.to_token_stream()), w, h);
                }
                return Some(parse_quote!(()));
            }
            self.fail(widget, "a picture needs its size: `ui.add_sized([width, height], Image::new(picture))`");
            return None;
        }
        if let Some(args) = made(widget, "Slider") {
            if let [value, Expr::Range(range)] = args.as_slice() {
                let ends = (range.start.as_deref().and_then(integer), range.end.as_deref().and_then(integer));
                let (Some(min), Some(max)) = ends else {
                    self.fail(range, "a slider's range is two numbers here, so that it can be a resource");
                    return None;
                };
                let (w, h) = size.unwrap_or((200, 16));
                let n = self.add(at, Kind::Slider(min as i16, max as i16), w, h);
                let k = self.slot(quote!(i16), quote!(0));
                let own = self.show_of(value, parse_quote!(::mac_toolbox_gui::__rt::show_i16(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, *#value);));
                return Some(self.handler(n, value, Some(own), parse_quote!(if ui.hit == #n { ::mac_toolbox_gui::__rt::drag(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #value) })));
            }
        }
        self.fail(widget, "the widgets are `Button::new(\"title\")`, `Label::new(text)`, `Image::new(picture)` and `Slider::new(&mut value, min..=max)` here");
        None
    }

    /// A call on `ui`, its arguments already read: note the item it makes, and
    /// say what is left of it at run time.
    fn widget(&mut self, name: &str, args: &[Expr], whole: &Expr) -> Option<Expr> {
        match (name, args) {
            ("label", [text]) => Some(self.label(whole, text, None)),
            ("button", [title]) => match literal(title) {
                Some(title) => Some(self.button(whole, ButtonSpec { title, default: false, shortcut: None }, None, None)),
                None => { self.fail(title, "a button's title is fixed text here, so that it can be a resource"); None }
            },
            ("add", [widget]) => self.added(whole, widget, None, None),
            ("add_sized", [size, widget]) => match size_of(size) {
                Some(size) => self.added(whole, widget, Some(size), None),
                None => { self.fail(size, "a size is two numbers here: `[width, height]`"); None }
            },
            ("add_enabled", [enabled, widget]) => self.added(whole, widget, None, Some(enabled)),
            ("checkbox", [value, title]) => match literal(title) {
                Some(title) => {
                    let n = self.add(whole, Kind::Text(5, title.clone()), width(&title) + 24, 16);
                    let k = self.slot(quote!(bool), quote!(false));
                    let own = self.show_of(value, parse_quote!(::mac_toolbox_gui::__rt::show_bool(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, *#value);));
                    let direct = format_ident!("__own_{}", own);
                    // The address is formed inside the branch: formed before the test,
                    // the compiler carries it through every branch of the click dispatch.
                    // A click always changes a check box, so where nothing else can be in the way it is set there and then.
                    Some(self.handler(n, value, Some(own), parse_quote!(if ui.hit == #n {
                        if #direct() { ::mac_toolbox_gui::__rt::toggle_shown(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #value) } else { ::mac_toolbox_gui::__rt::toggle(#value) }
                    })))
                }
                None => { self.fail(title, "a check box's title is fixed text here, so that it can be a resource"); None }
            },
            ("radio_value", [value, choice, title]) => match literal(title) {
                Some(title) => {
                    let n = self.add(whole, Kind::Text(6, title.clone()), width(&title) + 24, 16);
                    let k = self.slot(quote!(bool), quote!(false));
                    let own = self.show_of(value, parse_quote!(::mac_toolbox_gui::__rt::show_bool(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, *#value == #choice);));
                    let (direct, press) = (format_ident!("__own_{}", own), format_ident!("__radio_{}", own));
                    self.radios.push(Radio { show: own, item: n, slot: k.clone(), place: place_of(value), value: value.clone(), choice: choice.clone() });
                    // Radio buttons of one value are a group: where nothing else can be in the way, a click
                    // on one turns off whichever was on and turns it on, and none of them is compared.
                    Some(self.handler(n, value, None, parse_quote!(if ui.hit == #n {
                        if #direct() { #press(self, ui) } else { ::mac_toolbox_gui::__rt::set(#value, #choice) }
                    })))
                }
                None => { self.fail(title, "a radio button's title is fixed text here, so that it can be a resource"); None }
            },
            ("text_edit_singleline", [value]) => Some(self.field(whole, value, (160, 16))),
            _ => None,
        }
    }
    fn field(&mut self, whole: &Expr, value: &Expr, (w, h): (i16, i16)) -> Expr {
        {
            {
                let n = self.add(whole, Kind::Text(16, String::new()), w, h);
                if self.first_field == 0 && self.arms == 0 { self.first_field = n }
                let k = self.slot(quote!(u32), quote!(0));
                let own = self.show_of(value, parse_quote!(::mac_toolbox_gui::__rt::show_text(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, &*#value);));
                let late = format_ident!("__late_{}", own);
                self.fields.push((own, n, place_of(value), parse_quote!(::mac_toolbox_gui::__rt::read_late(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #value);)));
                // Where no show reads the text, a key only notes that the field is ahead of the
                // program; the text is fetched before the program's own code next runs.
                self.handler(n, value, Some(own), parse_quote!(if ui.hit == #n {
                    if #late() { ui.shown.#k = ::mac_toolbox_gui::__rt::TYPED_IN } else { ::mac_toolbox_gui::__rt::read_text(::mac_toolbox_gui::item!(ui, #n), &mut ui.shown.#k, #value) }
                }))
            }
        }
    }
    fn widget_more(&mut self, name: &str, args: &[Expr], whole: &Expr) -> Option<Expr> {
        match (name, args) {
            // Up to `max` buttons, titled from a list.
            ("buttons", [max, list]) => match integer(max) {
                Some(max) if max > 0 => {
                    self.open.push(Vec::new());
                    let first = self.items as i16 + 1;
                    for _ in 0..max { self.add(whole, Kind::Text(4, String::new()), 300, 20); }
                    let column = self.open.pop().unwrap();
                    self.open.last_mut().unwrap().push(Node::Column(column));
                    let k = self.slot(quote!(usize), quote!(0));
                    let max = max as i16;
                    self.show(parse_quote!(::mac_toolbox_gui::__rt::show_buttons(ui.dialog, #first, #max, &mut ui.shown.#k, fresh, #list);));
                    Some(parse_quote!(ui.hit_among(#first, #max)))
                }
                _ => { self.fail(max, "the most buttons there can be is a number here, so that they can be a resource"); None }
            },
            // A timer for as long as this is reached. The test stays where it is
            // written; the request is made at the end, for the state as it then is.
            ("every", [ticks]) => {
                self.guard(ticks);
                self.show(parse_quote!(ui.wake_every(#ticks);));
                Some(parse_quote!(ui.ticked()))
            }
            _ => None,
        }
    }

    /// A `match`. If its arms hold widgets, they are screens: the arms share one
    /// place in the window and one is shown at a time.
    fn screens(&mut self, e: &mut Expr) {
        let Expr::Match(m) = e else { return };
        self.forbid.push("the value a `match` looks at");
        self.visit_expr_mut(&mut m.expr);
        self.forbid.pop();
        let scrutinee = m.expr.clone();
        let mut stack = Vec::new();
        let mut show_arms = Vec::new();
        let mut default_arms = Vec::new();
        let (mut any, mut any_default) = (false, false);
        self.arms += 1;
        for arm in &mut m.arms {
            self.open.push(Vec::new());
            self.shows.push(Vec::new());
            self.defaults.push(None);
            let start = self.items;
            if let Some((_, guard)) = &mut arm.guard {
                self.forbid.push("the condition of a `match` arm");
                self.visit_expr_mut(guard);
                self.forbid.pop();
            }
            self.visit_expr_mut(&mut arm.body);
            let nodes = self.open.pop().unwrap();
            let shows = self.shows.pop().unwrap();
            let default = self.defaults.pop().unwrap();
            any |= !nodes.is_empty() || !shows.is_empty();
            any_default |= default.is_some();
            let (first, count) = (start as i16 + 1, (self.items - start) as i16);
            let pat = &arm.pat;
            let guard = arm.guard.as_ref().map(|(_, g)| quote!(if #g));
            show_arms.push(quote!(#pat #guard => {
                let fresh = !SKIP(ui.hit) && ::mac_toolbox_gui::__rt::show_arm(ui.dialog, &mut ui.shown.SLOT, #first, #count);
                #(#shows)*
            }));
            let default = default.unwrap_or_else(|| parse_quote!(0));
            default_arms.push(quote!(#pat #guard => #default,));
            stack.push(Node::Column(nodes));
        }
        self.arms -= 1;
        if !any { return }
        self.open.last_mut().unwrap().push(Node::Stack(stack));
        let k = self.slot(quote!((i16, i16)), quote!((0, 0)));
        // The slot's number is only known now.
        let skip = self.guard(&scrutinee);
        let show_arms: Vec<TokenStream> = show_arms.into_iter().map(|arm| rename_slot(rename(arm, "SKIP", &skip), &k)).collect();
        self.show(Stmt::Expr(parse_quote!(match #scrutinee { #(#show_arms)* }), None));
        if any_default {
            *self.defaults.last_mut().unwrap() = Some(parse_quote!(match #scrutinee { #(#default_arms)* }));
        }
    }

    /// `self.name(ui, ..)`, where `name` is another function of the block: its
    /// body takes the call's place, so its widgets are part of this window.
    fn inline(&mut self, e: &mut Expr) {
        let Expr::MethodCall(call) = e else { return };
        let name = call.method.to_string();
        let method = self.methods[&name].clone();
        let parameters: Vec<String> = method.sig.inputs.iter().filter_map(|input| match input {
            syn::FnArg::Typed(typed) => match &*typed.pat { Pat::Ident(ident) => Some(ident.ident.to_string()), _ => None },
            syn::FnArg::Receiver(_) => None,
        }).collect();
        let arguments: Vec<Expr> = call.args.iter().cloned().collect();
        if parameters.first().map(String::as_str) != Some("ui") || parameters.len() != arguments.len() {
            let whole = e.clone();
            return self.fail(&whole, format!("`{name}` is called as `self.{name}(ui, ..)` with one value for each of its other parameters"));
        }
        if self.depth >= 16 {
            let whole = e.clone();
            return self.fail(&whole, format!("`{name}` ends up calling itself"));
        }
        let mut body = method.block.clone();
        Substitute(parameters.into_iter().zip(arguments).skip(1).collect()).visit_block_mut(&mut body);
        self.used.insert(name);
        *e = Expr::Block(syn::ExprBlock { attrs: Vec::new(), label: None, block: body });
        self.depth += 1;
        self.visit_expr_mut(e);
        self.depth -= 1;
    }
}

/// Replace an identifier that stands for one only known later.
fn rename(tokens: TokenStream, from: &str, to: &syn::Ident) -> TokenStream {
    tokens.into_iter().map(|t| match t {
        proc_macro2::TokenTree::Ident(i) if i == from => proc_macro2::TokenTree::Ident(to.clone()),
        proc_macro2::TokenTree::Group(g) => {
            let mut group = proc_macro2::Group::new(g.delimiter(), rename(g.stream(), from, to));
            group.set_span(g.span());
            proc_macro2::TokenTree::Group(group)
        }
        other => other,
    }).collect()
}

/// A field of the program's own value, as text: `self.a.b`.
fn field_path(e: &Expr) -> Option<String> {
    match e {
        Expr::Path(p) if p.path.is_ident("self") => Some("self".into()),
        Expr::Field(f) => Some(format!("{}.{}", field_path(&f.base)?, f.member.to_token_stream())),
        Expr::Paren(p) => field_path(&p.expr),
        Expr::Group(g) => field_path(&g.expr),
        _ => None,
    }
}
/// The field a widget changes: its value is given as `&mut self.a.b`.
fn place_of(value: &Expr) -> Option<String> {
    match value {
        Expr::Reference(r) if r.mutability.is_some() => field_path(&r.expr).filter(|p| p != "self"),
        Expr::Paren(p) => place_of(&p.expr),
        Expr::Group(g) => place_of(&g.expr),
        _ => None,
    }
}
/// The fields an expression reads, if it is made of fields, constants and
/// operators alone. A call could read anything, so then there is no answer.
fn reads(e: &Expr, into: &mut Vec<String>) -> bool {
    if let Some(path) = field_path(e) {
        if path == "self" { return false }
        into.push(path);
        return true;
    }
    match e {
        Expr::Lit(_) | Expr::Path(_) => true,
        Expr::Paren(p) => reads(&p.expr, into),
        Expr::Group(g) => reads(&g.expr, into),
        Expr::Unary(u) => reads(&u.expr, into),
        Expr::Reference(r) => reads(&r.expr, into),
        Expr::Cast(c) => reads(&c.expr, into),
        Expr::Binary(b) => reads(&b.left, into) && reads(&b.right, into),
        _ => false,
    }
}
/// Two fields share storage only if one is inside the other: Rust's own rule.
fn overlap(a: &str, b: &str) -> bool {
    a == b || a.strip_prefix(b).is_some_and(|rest| rest.starts_with('.')) || b.strip_prefix(a).is_some_and(|rest| rest.starts_with('.'))
}
/// `true` if these statements do nothing but hold widgets: then a click on one
/// widget runs that widget's own code and nothing else. `bare` gets the widgets
/// that stand as statements of their own.
fn only_widgets(statements: &[Stmt], handlers: &HashMap<String, (i16, Option<String>, Option<usize>)>, bare: &mut Vec<String>) -> bool {
    statements.iter().all(|statement| match statement {
        Stmt::Expr(e, _) => only_widget(e, handlers, bare),
        Stmt::Item(_) => true,
        _ => false,
    })
}
fn only_widget(e: &Expr, handlers: &HashMap<String, (i16, Option<String>, Option<usize>)>, bare: &mut Vec<String>) -> bool {
    match e {
        Expr::Tuple(t) => t.elems.is_empty(),
        Expr::Paren(p) => only_widget(&p.expr, handlers, bare),
        Expr::Group(g) => only_widget(&g.expr, handlers, bare),
        Expr::Block(b) => b.label.is_none() && only_widgets(&b.block.stmts, handlers, bare),
        Expr::If(i) => {
            let text = e.to_token_stream().to_string();
            if handlers.contains_key(&text) { bare.push(text); return true }
            // What a button or a timer does is the program's own code: it runs only for that button or tick.
            i.else_branch.is_none() && matches!(&*i.cond, Expr::MethodCall(c) if (c.method == "clicked" && is_button(&c.receiver)) || (c.method == "ticked" && is_ui(&c.receiver)))
        }
        Expr::Match(m) => reads(&m.expr, &mut Vec::new()) && m.arms.iter().all(|arm| arm.guard.as_ref().map_or(true, |(_, g)| reads(g, &mut Vec::new())) && only_widget(&arm.body, handlers, bare)),
        Expr::MethodCall(_) => is_button(e),
        _ => false,
    }
}
fn is_button(e: &Expr) -> bool { matches!(e, Expr::MethodCall(c) if c.method == "button" && is_ui(&c.receiver)) }

/// Replace the placeholder `SLOT` in `ui.shown.SLOT`.
fn rename_slot(tokens: TokenStream, slot: &syn::Index) -> TokenStream {
    tokens.into_iter().map(|t| match t {
        proc_macro2::TokenTree::Ident(i) if i == "SLOT" => slot.to_token_stream().into_iter().next().unwrap(),
        proc_macro2::TokenTree::Group(g) => {
            let mut group = proc_macro2::Group::new(g.delimiter(), rename_slot(g.stream(), slot));
            group.set_span(g.span());
            proc_macro2::TokenTree::Group(group)
        }
        other => other,
    }).collect()
}

impl VisitMut for Reader {
    fn visit_expr_mut(&mut self, e: &mut Expr) {
        if self.error.is_some() { return }
        match e {
            Expr::Match(_) => return self.screens(e),
            // The test of an `if` is always reached; what is inside it is not.
            Expr::If(i) => {
                self.visit_expr_mut(&mut i.cond);
                self.forbid.push("an `if`");
                self.visit_block_mut(&mut i.then_branch);
                if let Some((_, otherwise)) = &mut i.else_branch { self.visit_expr_mut(otherwise) }
                self.forbid.pop();
                return;
            }
            Expr::While(_) | Expr::ForLoop(_) | Expr::Loop(_) => {
                self.forbid.push("a loop");
                visit_mut::visit_expr_mut(self, e);
                self.forbid.pop();
                return;
            }
            Expr::Closure(_) => {
                self.forbid.push("a closure");
                visit_mut::visit_expr_mut(self, e);
                self.forbid.pop();
                return;
            }
            Expr::MethodCall(call) if is_self(&call.receiver) && self.methods.contains_key(&call.method.to_string()) => return self.inline(e),
            Expr::MethodCall(call) if is_ui(&call.receiver) && (call.method == "horizontal" || call.method == "vertical") => {
                // A row or a column: read the closure where it stands, then leave only its body.
                let row = call.method == "horizontal";
                let Some(Expr::Closure(closure)) = call.args.first_mut() else {
                    let whole = e.clone();
                    return self.fail(&whole, "expected `|ui| { ... }`");
                };
                self.open.push(Vec::new());
                self.visit_expr_mut(&mut closure.body);
                let children = self.open.pop().unwrap();
                self.open.last_mut().unwrap().push(if row { Node::Row(children) } else { Node::Column(children) });
                let body = (*closure.body).clone();
                *e = body;
                return;
            }
            Expr::MethodCall(call) if is_ui(&call.receiver) && call.method == "paint" => {
                // An area the program draws. The drawing goes to the end of `ui`,
                // and runs when the window asks, the area appears, or `key` changes.
                let whole = Expr::MethodCall(call.clone());
                let args: Vec<Expr> = call.args.iter().cloned().collect();
                let parts = match args.as_slice() {
                    [size, key, Expr::Closure(closure)] => match (size_of(size), closure.inputs.iter().collect::<Vec<_>>().as_slice()) {
                        (Some(size), [area, port]) => Some((size, key.clone(), (*area).clone(), (*port).clone(), (*closure.body).clone())),
                        _ => None,
                    },
                    _ => None,
                };
                let Some(((w, h), key, area, port, body)) = parts else {
                    return self.fail(&whole, "an area is written `ui.paint([width, height], key, |area, port| ..)`");
                };
                let n = self.add(&whole, Kind::Area, w, h);
                let k = self.slot(quote!(i32), quote!(i32::MIN));
                let rect = format_ident!("__AREA_{}", n as usize);
                self.areas.push((rect.clone(), n as usize - 1));
                self.show(parse_quote!(
                    if ::mac_toolbox_gui::__rt::needs_paint(ui.updating(), fresh, &mut ui.shown.#k, ::mac_toolbox_gui::__rt::Key::key(#key)) {
                        let mut __port = ::mac_toolbox_gui::__rt::Port::begin(ui.dialog, #n);
                        {
                            let #area = #rect;
                            let #port = &mut __port;
                            #body;
                        }
                        __port.end();
                    }
                ));
                *e = parse_quote!(ui.button(#n));
                return;
            }
            _ => {}
        }
        visit_mut::visit_expr_mut(self, e);
        let replacement = match e {
            Expr::MethodCall(call) if is_ui(&call.receiver) => {
                let args: Vec<Expr> = call.args.iter().cloned().collect();
                let name = call.method.to_string();
                let whole = Expr::MethodCall(call.clone());
                match self.widget(&name, &args, &whole) { Some(e) => Some(e), None => self.widget_more(&name, &args, &whole) }
            }
            _ => None,
        };
        if let Some(new) = replacement { *e = new }
    }
}

fn size(node: &Node) -> (i16, i16) {
    let along = |sizes: &[i16]| sizes.iter().sum::<i16>() + GAP * (sizes.len().max(1) as i16 - 1);
    let across = |sizes: &[i16]| sizes.iter().copied().max().unwrap_or(0);
    let sizes = |children: &[Node]| -> (Vec<i16>, Vec<i16>) { children.iter().map(size).unzip() };
    match node {
        Node::Leaf(leaf) => (leaf.w, leaf.h),
        Node::Row(children) => { let (w, h) = sizes(children); (along(&w), across(&h)) }
        Node::Column(children) => { let (w, h) = sizes(children); (across(&w), along(&h)) }
        Node::Stack(children) => { let (w, h) = sizes(children); (across(&w), across(&h)) }
    }
}
/// (top, left, bottom, right) for every item.
fn place<'a>(node: &'a Node, left: i16, top: i16, out: &mut Vec<(&'a Leaf, [i16; 4])>) {
    match node {
        Node::Leaf(leaf) => out.push((leaf, [top, left, top + leaf.h, left + leaf.w])),
        Node::Row(children) => { let mut x = left; for child in children { place(child, x, top, out); x += size(child).0 + GAP } }
        Node::Column(children) => { let mut y = top; for child in children { place(child, left, y, out); y += size(child).1 + GAP } }
        Node::Stack(children) => for child in children { place(child, left, top, out) },
    }
}

struct Options { id: i16, title: String, at: (i16, i16), modal: bool }

pub fn window(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut options = Options { id: 128, title: String::new(), at: (40, 60), modal: false };
    syn::parse::Parser::parse2(syn::meta::parser(|meta| {
        if meta.path.is_ident("id") { options.id = meta.value()?.parse::<syn::LitInt>()?.base10_parse()? }
        else if meta.path.is_ident("title") { options.title = meta.value()?.parse::<LitStr>()?.value() }
        else if meta.path.is_ident("modal") { options.modal = true }
        else if meta.path.is_ident("at") {
            let content;
            meta.value()?;
            syn::parenthesized!(content in meta.input);
            let left: syn::LitInt = content.parse()?;
            content.parse::<syn::Token![,]>()?;
            let top: syn::LitInt = content.parse()?;
            options.at = (left.base10_parse()?, top.base10_parse()?);
        }
        else { return Err(meta.error("expected `id`, `title`, `at` or `modal`")) }
        Ok(())
    }), attr)?;
    let block: ItemImpl = syn::parse2(item)?;
    if block.trait_.is_some() {
        return Err(syn::Error::new_spanned(&block, "`#[window]` goes on a type's own `impl` block, the one that holds its `ui` function"));
    }
    let methods: HashMap<String, ImplItemFn> = block.items.iter().filter_map(|i| match i {
        ImplItem::Fn(f) => Some((f.sig.ident.to_string(), f.clone())),
        _ => None,
    }).collect();
    let Some(mut entry) = methods.get("ui").cloned() else {
        return Err(syn::Error::new_spanned(&block.self_ty, "`#[window]` needs a function `fn ui(&mut self, ui: &mut Ui<Self>)` in this block"));
    };

    let read = |reserve_default: bool, entry: &mut ImplItemFn| {
        let mut reader = Reader {
            methods: methods.clone(), used: HashSet::new(), open: vec![Vec::new()], shows: vec![Vec::new()], defaults: vec![None], slots: Vec::new(),
            items: reserve_default as usize, arms: 0, forbid: Vec::new(), depth: 0, areas: Vec::new(),
            reserve_default, top_default: false, outlines: Vec::new(), first_field: 0, guards: Vec::new(), handlers: HashMap::new(), fields: Vec::new(), radios: Vec::new(), error: None,
        };
        reader.visit_block_mut(&mut entry.block);
        reader
    };
    // A first reading only says whether there is a default button to be item 1.
    let first = read(false, &mut entry.clone());
    if let Some(error) = first.error { return Err(error) }
    let mut reader = read(first.top_default, &mut entry);
    if let Some(error) = reader.error { return Err(error) }

    let root = Node::Column(reader.open.pop().unwrap());
    let (w, h) = size(&root);
    let mut placed = Vec::new();
    place(&root, PAD, PAD, &mut placed);
    placed.sort_by_key(|(leaf, _)| leaf.number);
    let rects: HashMap<usize, [i16; 4]> = placed.iter().map(|(leaf, at)| (leaf.number, *at)).collect();

    let id = options.id;
    let first_control = 128 + (id - 128) * 32;
    let mut controls: Vec<(i16, encode::Control)> = Vec::new();
    // (item number, the item, the constant a picture item's ID comes from)
    let mut items: Vec<(usize, encode::DialogItem, Option<String>)> = Vec::new();
    for (leaf, at) in &placed {
        // An item in a `match` arm starts out off the screen, where `HideDialogItem` would put it.
        let [top, left, bottom, right] = *at;
        let bounds = if leaf.hidden { [top, left + HIDDEN, bottom, right + HIDDEN] } else { *at };
        let (kind, enabled, constant) = match &leaf.kind {
            Kind::Text(4, text) => (encode::ItemKind::Button(text.clone()), true, None),
            Kind::Text(5, text) => (encode::ItemKind::CheckBox(text.clone()), true, None),
            Kind::Text(6, text) => (encode::ItemKind::RadioButton(text.clone()), true, None),
            Kind::Text(16, text) => (encode::ItemKind::EditText(text.clone()), true, None),
            Kind::Text(_, text) => (encode::ItemKind::StaticText(text.clone()), false, None),
            Kind::Picture(picture) => (encode::ItemKind::Picture(0), false, Some(format!("::mac_toolbox_gui::Picture::id({picture})"))),
            Kind::AnyPicture => (encode::ItemKind::Picture(0), false, None),
            Kind::Area => (encode::ItemKind::UserItem, true, None),
            Kind::Slider(min, max) => {
                let control = first_control + controls.len() as i16;
                controls.push((control, encode::Control { bounds, value: 0, visible: true, max: *max, min: *min, proc_id: 16, ref_con: 0, title: String::new() }));
                (encode::ItemKind::Control(control), true, None)
            }
        };
        items.push((leaf.number, encode::DialogItem { bounds, kind, enabled }, constant));
    }
    // The outline of a default button: a user item 4 pixels larger all round.
    for (number, button, hidden) in &reader.outlines {
        let [top, left, bottom, right] = rects[button];
        let shift = if *hidden { HIDDEN } else { 0 };
        let bounds = [top - 4, left - 4 + shift, bottom + 4, right + 4 + shift];
        items.push((*number, encode::DialogItem { bounds, kind: encode::ItemKind::UserItem, enabled: false }, None));
    }
    items.sort_by_key(|(number, ..)| *number);
    let at_type = &block.self_ty;
    let encoded = |result: Result<Vec<u8>, String>| result.map_err(|message| syn::Error::new_spanned(at_type, message));
    let dialog_items: Vec<encode::DialogItem> = items.iter().map(|(_, item, _)| item.clone()).collect();
    let item_bytes = encoded(encode::ditl(&dialog_items))?;
    // A picture's ID is a constant of the program: rustc writes it into the bytes.
    // It is the last word of its item, and every item before it is whole.
    let mut patches = Vec::new();
    for (index, (.., constant)) in items.iter().enumerate() {
        if let Some(expr) = constant {
            let offset = encoded(encode::ditl(&dialog_items[..=index]))?.len() - 2;
            patches.push(registry::Patch { offset, expr: expr.clone(), bytes: 0 });
        }
    }
    let outlines = reader.outlines.iter().map(|(number, _, _)| *number as i16 + 1);
    let first_field = reader.first_field;
    let areas = reader.areas.iter().map(|(name, number)| {
        let [top, left, bottom, right] = rects[number];
        quote!(const #name: ::mac_toolbox_gui::Rect = ::mac_toolbox_gui::Rect { top: #top, left: #left, bottom: #bottom, right: #right };)
    });

    // One run of the function does everything: clicks where they are written, then every show.
    if let Some(Stmt::Expr(_, semi @ None)) = entry.block.stmts.last_mut() { *semi = Some(Default::default()) }
    let statements = &entry.block.stmts;
    let shows = reader.shows.pop().unwrap();
    let default = reader.defaults.pop().unwrap().unwrap_or_else(|| parse_quote!(0));
    let (slot_types, slot_starts): (Vec<_>, Vec<_>) = reader.slots.iter().cloned().unzip();
    let item_count = reader.items;
    // A click on a widget that only changes its own field cannot change what a show
    // of some other field says, so that show is skipped for it. This holds when the
    // function has nothing but widgets in it; if it has other code, nothing is skipped.
    let mut bare = Vec::new();
    let narrow = only_widgets(&entry.block.stmts, &reader.handlers, &mut bare);
    // (item, field, the widget's own show) of each widget whose click changes that field and nothing else.
    let own: Vec<(i16, String, Option<usize>)> = if narrow {
        bare.iter().filter_map(|text| { let (item, place, show) = &reader.handlers[text]; place.clone().map(|place| (*item, place, *show)) }).collect()
    } else { Vec::new() };
    // A text field is fetched late if no other show reads its text.
    let late: Vec<&(usize, i16, Option<String>, Stmt)> = reader.fields.iter().filter(|(show, item, place, _)| {
        let Some(place) = place else { return false };
        own.iter().any(|(own_item, _, _)| own_item == item)
            && reader.guards.iter().enumerate().all(|(index, fields)| index == *show || matches!(fields, Some(fields) if !fields.iter().any(|field| overlap(place, field))))
    }).collect();
    // Radio buttons given the same field, every one of them a statement of its own.
    let mut groups: Vec<Vec<&Radio>> = Vec::new();
    for radio in &reader.radios {
        let Some(place) = &radio.place else { continue };
        if !own.iter().any(|(item, _, _)| *item == radio.item) { continue }
        match groups.iter_mut().find(|group| group[0].place.as_ref() == Some(place)) {
            Some(group) => group.push(radio),
            None => groups.push(vec![radio]),
        }
    }
    let ty_for_radios = &block.self_ty;
    let me = format_ident!("__me");
    let presses: Vec<TokenStream> = reader.radios.iter().map(|radio| {
        let name = format_ident!("__radio_{}", radio.show);
        let body = match groups.iter().find(|group| group.iter().any(|other| other.show == radio.show)) {
            Some(group) => {
                let (item, slot) = (radio.item, &radio.slot);
                let value = rename(radio.value.to_token_stream(), "self", &me);
                let choice = rename(radio.choice.to_token_stream(), "self", &me);
                let off = group.iter().filter(|other| other.show != radio.show).map(|other| {
                    let (item, slot) = (other.item, &other.slot);
                    quote!(if ui.shown.#slot { ::mac_toolbox_gui::__rt::set_bool(::mac_toolbox_gui::item!(ui, #item), &mut ui.shown.#slot, false) })
                });
                quote! {
                    if !ui.shown.#slot {
                        ::mac_toolbox_gui::__rt::set(#value, #choice);
                        #(#off)*
                        ::mac_toolbox_gui::__rt::set_bool(::mac_toolbox_gui::item!(ui, #item), &mut ui.shown.#slot, true);
                    }
                }
            }
            None => quote!(),
        };
        quote!(#[allow(dead_code, unused_variables)] #[inline(always)] fn #name(#me: &mut #ty_for_radios, ui: &mut ::mac_toolbox_gui::__rt::Ui<'_, #ty_for_radios>) { #body })
    }).collect();
    let skips: Vec<TokenStream> = reader.guards.iter().enumerate().map(|(index, fields)| {
        let (skip, direct, is_late) = (format_ident!("__skip_{}", index), format_ident!("__own_{}", index), format_ident!("__late_{}", index));
        let mut items: Vec<i16> = match fields {
            Some(fields) => own.iter().filter(|(_, place, _)| !fields.iter().any(|field| overlap(place, field))).map(|(item, _, _)| *item).collect(),
            None => Vec::new(),
        };
        // The widget's own click leaves it showing the right thing.
        let mine = own.iter().find(|(_, _, show)| *show == Some(index));
        if let Some((item, _, _)) = mine { items.push(*item) }
        // So does a click on any radio button of its group.
        let group = groups.iter().find(|group| group.iter().any(|radio| radio.show == index));
        if let Some(group) = group { items.extend(group.iter().map(|radio| radio.item)) }
        let (mine, is_late_now) = (mine.is_some() || group.is_some(), late.iter().any(|(show, ..)| *show == index));
        let test = if items.is_empty() { quote!(false) } else { quote!(matches!(hit, #(#items)|*)) };
        quote! {
            #[allow(unused_variables)] #[inline(always)] fn #skip(hit: i16) -> bool { #test }
            #[allow(dead_code)] #[inline(always)] fn #direct() -> bool { #mine }
            #[allow(dead_code)] #[inline(always)] fn #is_late() -> bool { #is_late_now }
        }
    }).collect();
    let fetch_late = if late.is_empty() { quote!() } else {
        let fetches = late.iter().map(|(.., fetch)| fetch);
        let items = own.iter().map(|(item, _, _)| *item);
        quote!(if !matches!(ui.hit, #(#items)|*) { #(#fetches)* })
    };
    let ty = &block.self_ty;
    let title = &options.title;
    let (left, top) = options.at;
    let (bottom, right) = (top + h + 2 * PAD, left + w + 2 * PAD);
    let proc_id: i16 = if options.modal { 1 } else { 4 };
    let meta = registry::ResMeta::default();
    let dialog = encode::Dialog {
        bounds: [top, left, bottom, right], proc_id, visible: true, go_away: false, ref_con: 0, ditl_id: id,
        title: title.clone(), position: 0,
    };
    let define = (|| -> Result<(), String> {
        for (control, definition) in &controls { registry::define("CNTL", *control, &meta, &encode::cntl(definition)?, Vec::new())? }
        registry::define("DLOG", id, &meta, &encode::dlog(&dialog)?, Vec::new())?;
        registry::define("DITL", id, &meta, &item_bytes, patches.clone())
    })();
    let resources = registry::take_embedded();
    encoded(define.map(|()| Vec::new()))?;
    let host_items = patched(&item_bytes, &patches)?;
    let rest = block.items.iter().filter(|i| match i {
        ImplItem::Fn(f) => f.sig.ident != "ui" && !reader.used.contains(&f.sig.ident.to_string()),
        _ => true,
    });
    let (attrs, generics) = (&block.attrs, &block.generics);
    Ok(quote! {
        impl ::mac_toolbox_gui::__rt::Window for #ty {
            const ID: i16 = #id;
            type Shown = (#(#slot_types,)*);
            const SHOWN: Self::Shown = (#(#slot_starts,)*);
            type Handles = [usize; #item_count];
            const HANDLES: Self::Handles = [0; #item_count];
            const RESOURCES: () = { #resources };
            const OUTLINES: &'static [i16] = &[#(#outlines),*];
            const FIRST_FIELD: i16 = #first_field;
            const HOST_TITLE: &'static str = #title;
            const HOST_ITEMS: &'static [u8] = #host_items;
            #[allow(unused_variables)]
            fn default_item(&self) -> i16 { #default }
            #[allow(unused_variables, unused_braces, clippy::all)]
            fn ui(&mut self, ui: &mut ::mac_toolbox_gui::__rt::Ui<Self>) {
                #(#areas)*
                #(#skips)*
                #(#presses)*
                #fetch_late
                #(#statements)*
                let fresh = false;
                #(#shows)*
            }
        }
        #(#attrs)*
        impl #generics #ty { #(#rest)* }
    })
}

// ---------------------------------------------------------------------------
// #[menu_bar]
// ---------------------------------------------------------------------------

struct MenuItem { text: String, key: Option<char>, separator: bool }
struct Menu { title: String, name: String, items: Vec<MenuItem> }
/// The Apple menu's title: the apple, one character of the system font.
const APPLE: &str = "\u{14}";
struct MenuReader { menus: Vec<Menu>, standard_edit: bool, inside: bool, shows: Vec<Stmt>, slots: Vec<(TokenStream, TokenStream)>, error: Option<syn::Error> }

impl MenuReader {
    fn fail(&mut self, at: &dyn ToTokens, message: &str) {
        if self.error.is_none() { self.error = Some(syn::Error::new_spanned(at, message)) }
    }
    /// A new item of the menu being read: (menu ID, item number).
    fn item(&mut self, at: &dyn ToTokens, text: String, key: Option<char>, separator: bool) -> (i16, i16) {
        if !self.inside { self.fail(at, "a menu item goes inside `ui.menu_button(\"Title\", |ui| { .. })`") }
        let menu = 127 + self.menus.len() as i16;
        let Some(current) = self.menus.last_mut() else { return (0, 0) };
        current.items.push(MenuItem { text, key, separator });
        (menu, current.items.len() as i16)
    }
    fn slot(&mut self, ty: TokenStream, start: TokenStream) -> syn::Index {
        self.slots.push((ty, start));
        syn::Index::from(self.slots.len() - 1)
    }
}

impl VisitMut for MenuReader {
    fn visit_expr_mut(&mut self, e: &mut Expr) {
        if self.error.is_some() { return }
        let Expr::MethodCall(call) = e else { return visit_mut::visit_expr_mut(self, e) };
        if !is_ui(&call.receiver) { return visit_mut::visit_expr_mut(self, e) }
        let whole = Expr::MethodCall(call.clone());
        let name = call.method.to_string();
        let mut args: Vec<Expr> = call.args.iter().cloned().collect();
        let replacement: Option<Expr> = match (name.as_str(), args.as_mut_slice()) {
            ("apple_menu", [Expr::Closure(closure)]) | ("menu_button", [_, Expr::Closure(closure)]) => {
                let title = if name == "apple_menu" { Some(APPLE.to_string()) } else { literal(&call.args[0]) };
                let Some(title) = title else { return self.fail(&whole, "a menu's title is fixed text") };
                let shown = if name == "apple_menu" { "Apple".to_string() } else { title.clone() };
                self.menus.push(Menu { title, name: shown, items: Vec::new() });
                self.inside = true;
                self.visit_expr_mut(&mut closure.body);
                self.inside = false;
                Some((*closure.body).clone())
            }
            // The standard Edit menu, which the system and the Dialog Manager act on.
            ("edit_menu", []) => {
                self.standard_edit = true;
                let item = |text: &str, key: Option<char>| MenuItem { text: text.into(), key, separator: text == "-" };
                self.menus.push(Menu { title: "Edit".into(), name: "Edit".into(), items: vec![
                    item("Undo", Some('Z')), item("-", None), item("Cut", Some('X')), item("Copy", Some('C')), item("Paste", Some('V')), item("Clear", None),
                ] });
                Some(parse_quote!(()))
            }
            ("separator", []) => { self.item(&whole, "-".into(), None, true); Some(parse_quote!(())) }
            ("button", [title]) => match literal(title) {
                Some(title) => { let (m, i) = self.item(&whole, title, None, false); Some(parse_quote!(ui.chosen(#m, #i))) }
                None => return self.fail(&whole, "a menu item's text is fixed here, so that it can be a resource"),
            },
            ("add", [widget]) | ("add_enabled", [_, widget]) => match button_spec(widget) {
                Some(spec) => {
                    let (m, i) = self.item(&whole, spec.title, spec.shortcut, false);
                    if name == "add_enabled" {
                        let enabled = &call.args[0];
                        let k = self.slot(quote!(bool), quote!(true));
                        self.shows.push(parse_quote!(::mac_toolbox_gui::__rt::show_menu_enabled(#m, #i, &mut ui.shown.#k, #enabled);));
                    }
                    Some(parse_quote!(ui.chosen(#m, #i)))
                }
                None => return self.fail(&whole, "a menu item is written `Button::new(\"text\")`, with `.shortcut('N')` for its Command key"),
            },
            ("checkbox", [value, title]) => match literal(title) {
                Some(title) => {
                    let (m, i) = self.item(&whole, title, None, false);
                    let k = self.slot(quote!(bool), quote!(false));
                    self.shows.push(parse_quote!(::mac_toolbox_gui::__rt::show_menu_check(#m, #i, &mut ui.shown.#k, *#value);));
                    Some(parse_quote!(if ui.chosen(#m, #i).clicked() { ::mac_toolbox_gui::__rt::toggle(#value) }))
                }
                None => return self.fail(&whole, "a menu item's text is fixed here, so that it can be a resource"),
            },
            _ => None,
        };
        match replacement {
            Some(new) => *e = new,
            None => visit_mut::visit_expr_mut(self, e),
        }
    }
}

pub fn menu_bar(item: TokenStream) -> syn::Result<TokenStream> {
    let mut function: ImplItemFn = syn::parse2(item)?;
    let mut reader = MenuReader { menus: Vec::new(), standard_edit: false, inside: false, shows: Vec::new(), slots: Vec::new(), error: None };
    reader.visit_block_mut(&mut function.block);
    if let Some(error) = reader.error { return Err(error) }

    let meta = registry::ResMeta::default();
    let mut ids = Vec::new();
    let define = (|| -> Result<(), String> {
        for (index, menu) in reader.menus.iter().enumerate() {
            let id = 128 + index as i16;
            ids.push(id);
            let items: Vec<encode::MenuItem> = menu.items.iter().map(|item| encode::MenuItem {
                text: if item.separator { "-".to_string() } else { item.text.clone() }, key: item.key, ..Default::default()
            }).collect();
            registry::define("MENU", id, &meta, &encode::menu(id, &menu.title, &items)?, Vec::new())?;
        }
        registry::define("MBAR", 128, &meta, &encode::mbar(&ids), Vec::new())
    })();
    let resources = registry::take_embedded();
    define.map_err(|message| syn::Error::new_spanned(&function.sig.ident, message))?;
    let id_of = |title: &str| reader.menus.iter().position(|menu| menu.title == title).map_or(0, |index| 128 + index as i16);
    let (apple_menu, edit_menu) = (id_of(APPLE), if reader.standard_edit { id_of("Edit") } else { 0 });
    let apple_items = reader.menus.iter().find(|menu| menu.title == APPLE).map_or(0, |menu| menu.items.len() as i16);
    let names = reader.menus.iter().map(|menu| {
        let (name, items) = (&menu.name, menu.items.iter().map(|i| &i.text));
        quote!((#name, &[#(#items),*]))
    });
    if let Some(Stmt::Expr(_, semi @ None)) = function.block.stmts.last_mut() { *semi = Some(Default::default()) }
    let statements = &function.block.stmts;
    let shows = &reader.shows;
    let (slot_types, slot_starts): (Vec<_>, Vec<_>) = reader.slots.iter().cloned().unzip();
    Ok(quote! {
        type MenuShown = (#(#slot_types,)*);
        const MENU_SHOWN: Self::MenuShown = (#(#slot_starts,)*);
        const MENU_RESOURCES: () = { #resources };
        const HOST_MENUS: &'static [(&'static str, &'static [&'static str])] = &[#(#names),*];
        const APPLE_MENU: i16 = #apple_menu;
        const APPLE_ITEMS: i16 = #apple_items;
        const EDIT_MENU: i16 = #edit_menu;
        #[allow(unused_braces)]
        fn menus(&mut self, ui: &mut ::mac_toolbox_gui::__rt::Menus<Self>) {
            #(#statements)*
            #(#shows)*
        }
    })
}
