//! Where the code a macro writes finds the framework, for programs that
//! depend on the `mac-toolbox` facade alone.
//!
//! Every macro of the three proc-macro crates writes absolute paths into the
//! individual crates (`::mac_toolbox_core::...`, `::mac_toolbox_rsrc::...`,
//! `::mac_toolbox_sys::...`, `::mac_toolbox_app::...`, `::mac_toolbox_gui::...`).
//! Those resolve only in a crate that depends on each of them directly. The
//! facade re-exports each macro through a second entry point (`__facade_*`)
//! that runs the same macro and then rewrites those paths to the facade's
//! hidden module, `<root>::core::...`, `<root>::rsrc::...` and so on
//! ([`rebase`]). The ordinary entry points are not touched, so code that
//! depends on the individual crates gets exactly the tokens it always got.
//! Only the paths the macro wrote are rewritten: the program's own tokens go
//! into the macro with the crates' names hidden ([`protect`]) and come out as
//! the program wrote them ([`unprotect`]), so a program that also depends on
//! `mac-toolbox-app` (say) and writes `::mac_toolbox_app::...` inside an item
//! under a facade attribute keeps that path ([`facade_attribute`]).
//!
//! The root is `::mac_toolbox::__private` unless the attribute starts with
//! `crate = <path to the facade>` ([`split_crate_arg`]), which a renamed
//! dependency needs (`mtb = { package = "mac-toolbox" }`: `#[mac_main(crate = mtb)]`),
//! and which the facade's own `macro_rules!` macros pass as `$crate`. Function-like
//! macros (`p!`, `m!`, `p_rsrc!`) always get `$crate` from the facade's
//! wrappers, so they work under any name.
//!
//! Compiled into all three proc-macro crates with `#[path]`, as `encode.rs` is.
use proc_macro2::{Delimiter, Group, Ident, Punct, Spacing, TokenStream, TokenTree};
use quote::quote;

/// The crates the macros' output names, and the facade's module for each.
const CRATES: &[(&str, &str)] = &[
    ("mac_toolbox_core", "core"),
    ("mac_toolbox_rsrc", "rsrc"),
    ("mac_toolbox_sys", "sys"),
    ("mac_toolbox_app", "app"),
    ("mac_toolbox_gui", "gui"),
];

/// Splits a leading `crate = <path>` (and the comma after it) off an
/// attribute's arguments. The result is the root the paths are rewritten to
/// (`<path>::__private`, by default `::mac_toolbox::__private`) and the rest
/// of the arguments, for the macro itself.
pub fn split_crate_arg(attr: TokenStream) -> syn::Result<(TokenStream, TokenStream)> {
    let tokens: Vec<TokenTree> = attr.into_iter().collect();
    let is_crate = matches!(tokens.first(), Some(TokenTree::Ident(i)) if i == "crate");
    let is_eq = matches!(tokens.get(1), Some(TokenTree::Punct(p)) if p.as_char() == '=');
    if !(is_crate && is_eq) {
        return Ok((quote!(::mac_toolbox::__private), tokens.into_iter().collect()));
    }
    let mut path = TokenStream::new();
    let mut rest = tokens.into_iter().skip(2);
    for token in rest.by_ref() {
        if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
            break;
        }
        path.extend([token]);
    }
    if path.is_empty() {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "`crate = ` needs the path of the `mac-toolbox` crate, for example `crate = mac_toolbox`",
        ));
    }
    Ok((quote!(#path::__private), rest.collect()))
}

/// For a function-like macro of the facade: the input starts with the root in
/// parentheses (`($crate::__private) "text"`, written by the facade's
/// `macro_rules!` wrapper). Returns the root and the rest.
pub fn split_root_group(input: TokenStream) -> syn::Result<(TokenStream, TokenStream)> {
    let mut tokens = input.into_iter();
    match tokens.next() {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => Ok((g.stream(), tokens.collect())),
        _ => Err(syn::Error::new(proc_macro2::Span::call_site(), "expected the facade's root in parentheses")),
    }
}

/// The prefix [`protect`] gives the program's own mentions of the crates.
const KEEP: &str = "__mac_toolbox_facade_keep__";

/// Renames every identifier of the program's own tokens that is one of the
/// crates' names (`mac_toolbox_app` to `__mac_toolbox_facade_keep__mac_toolbox_app`),
/// so that [`rebase`], which runs over the macro's whole output, leaves the
/// paths the program wrote alone. [`unprotect`] puts the names back.
pub fn protect(tokens: TokenStream) -> TokenStream {
    rename(tokens, &|name| CRATES.iter().any(|(krate, _)| name == *krate).then(|| format!("{KEEP}{name}")))
}

/// Undoes [`protect`].
pub fn unprotect(tokens: TokenStream) -> TokenStream {
    rename(tokens, &|name| name.strip_prefix(KEEP).map(str::to_owned))
}

fn rename(tokens: TokenStream, f: &dyn Fn(&str) -> Option<String>) -> TokenStream {
    tokens
        .into_iter()
        .map(|token| match token {
            TokenTree::Ident(ident) => match f(&ident.to_string()) {
                Some(name) => TokenTree::Ident(Ident::new(&name, ident.span())),
                None => TokenTree::Ident(ident),
            },
            TokenTree::Group(g) => {
                let mut group = Group::new(g.delimiter(), rename(g.stream(), f));
                group.set_span(g.span());
                TokenTree::Group(group)
            }
            other => other,
        })
        .collect()
}

/// A facade attribute: splits off `crate = <path>`, runs `expand` (given the
/// root, the arguments and the item) on the program's tokens with the crates'
/// names protected, and rewrites only the paths the macro wrote itself.
pub fn facade_attribute(
    attr: TokenStream,
    item: TokenStream,
    expand: impl FnOnce(&TokenStream, TokenStream, TokenStream) -> TokenStream,
) -> TokenStream {
    match split_crate_arg(attr) {
        Ok((root, attr)) => unprotect(rebase(expand(&root, protect(attr), protect(item)), &root)),
        Err(e) => e.to_compile_error(),
    }
}

/// Rewrites `::mac_toolbox_<crate>` at the start of a path to `<root>::<module>`,
/// in groups too. Everything else, spans included, stays as it is.
pub fn rebase(tokens: TokenStream, root: &TokenStream) -> TokenStream {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut out: Vec<TokenTree> = Vec::with_capacity(tokens.len());
    let mut i = 0;
    while i < tokens.len() {
        if let (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)), Some(TokenTree::Ident(name))) =
            (tokens.get(i), tokens.get(i + 1), tokens.get(i + 2))
        {
            let leading = a.as_char() == ':' && a.spacing() == Spacing::Joint && b.as_char() == ':';
            // Not the middle of a path (`a::mac_toolbox_core`): the token before is no identifier
            // other than a lifetime's (`&'a ::...`) or a keyword that may come before a path.
            let lifetime = matches!(out.len().checked_sub(2).map(|n| &out[n]), Some(TokenTree::Punct(p)) if p.as_char() == '\'');
            let starts_path = match out.last() {
                Some(TokenTree::Ident(prev)) => {
                    lifetime
                        || matches!(prev.to_string().as_str(), "as" | "use" | "impl" | "for" | "dyn" | "in" | "return" | "pub" | "mut" | "const" | "static" | "let" | "if" | "match" | "else" | "where" | "move" | "break" | "unsafe")
                }
                _ => true,
            };
            if leading && starts_path {
                if let Some((_, module)) = CRATES.iter().find(|(krate, _)| name == krate) {
                    out.extend(root.clone());
                    out.push(TokenTree::Punct(Punct::new(':', Spacing::Joint)));
                    out.push(TokenTree::Punct(Punct::new(':', Spacing::Alone)));
                    out.push(TokenTree::Ident(Ident::new(module, name.span())));
                    i += 3;
                    continue;
                }
            }
        }
        match &tokens[i] {
            TokenTree::Group(g) => {
                let mut group = Group::new(g.delimiter(), rebase(g.stream(), root));
                group.set_span(g.span());
                out.push(TokenTree::Group(group));
            }
            other => out.push(other.clone()),
        }
        i += 1;
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebase_paths() {
        let root = quote!(::mac_toolbox::__private);
        let out = rebase(
            quote!(impl ::mac_toolbox_core::menus::MenuItemLookup for X { fn f() -> <T as ::mac_toolbox_rsrc::A>::B { ::mac_toolbox_gui::item!(ui, 1) } }),
            &root,
        );
        let s = out.to_string();
        assert!(!s.contains("mac_toolbox_core") && !s.contains("mac_toolbox_rsrc") && !s.contains("mac_toolbox_gui"), "{s}");
        assert!(s.contains(":: mac_toolbox :: __private :: core :: menus"), "{s}");
        assert!(s.contains("as :: mac_toolbox :: __private :: rsrc :: A"), "{s}");
        assert!(s.contains(":: mac_toolbox :: __private :: gui :: item !"), "{s}");
        // Not a path's first segment, and not one of the crates: unchanged.
        let s = rebase(quote!(fn f<'a>(b: &'a ::mac_toolbox_core::P) -> &'a ::mac_toolbox_core::P { b }), &root).to_string();
        assert!(!s.contains("mac_toolbox_core"), "{s}");
        let other = quote!(a::mac_toolbox_core::X; ::core::option::Option::None; ::mac_toolbox_other::Y);
        assert_eq!(rebase(other.clone(), &root).to_string(), other.to_string());
    }

    #[test]
    fn program_paths_kept() {
        let root = quote!(::mac_toolbox::__private);
        // The program wrote `::mac_toolbox_app::...`; the macro wrote `::mac_toolbox_core::...`.
        let program = quote!(fn main() { ::mac_toolbox_app::AppBuilder::new(); use mac_toolbox_gui::Ui; });
        let out = facade_attribute(quote!(), program.clone(), |_, _, item| {
            quote!(#item fn entry() { ::mac_toolbox_core::processes::enter(); })
        });
        let s = out.to_string();
        assert!(s.contains(":: mac_toolbox_app :: AppBuilder"), "{s}");
        assert!(s.contains("use mac_toolbox_gui :: Ui"), "{s}");
        assert!(s.contains(":: mac_toolbox :: __private :: core :: processes"), "{s}");
        assert!(!s.contains(KEEP), "{s}");
        // With `crate = ...`, the arguments are protected too.
        let out = facade_attribute(quote!(crate = mtb, x = ::mac_toolbox_rsrc::Y), quote!(), |root, attr, _| {
            assert_eq!(root.to_string(), "mtb :: __private");
            attr
        });
        assert_eq!(out.to_string(), "x = :: mac_toolbox_rsrc :: Y");
    }

    #[test]
    fn crate_arg() {
        let (root, rest) = split_crate_arg(quote!(crate = mtb, id = 128, title = "File")).unwrap();
        assert_eq!(root.to_string(), "mtb :: __private");
        assert_eq!(rest.to_string(), "id = 128 , title = \"File\"");
        let (root, rest) = split_crate_arg(quote!(id = 128)).unwrap();
        assert_eq!(root.to_string(), ":: mac_toolbox :: __private");
        assert_eq!(rest.to_string(), "id = 128");
        let (root, rest) = split_crate_arg(quote!(crate = ::a::b)).unwrap();
        assert_eq!(root.to_string(), ":: a :: b :: __private");
        assert!(rest.is_empty());
        assert!(split_crate_arg(quote!(crate = , std)).is_err());
    }
}
