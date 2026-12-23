//! Text with styles: all runs of a field at once, where its lines are, and
//! room between them for something of the program's own.
//!
//! Each line of a field with styles has a height of its own. One that is
//! higher than its text leaves a gap, in which a program can draw: a comment
//! under the line it is about, a picture, or a table in place of the lines
//! that say the same. TextEdit sets the heights again whenever it lays the
//! text out, so [`TextEditHandle::set_gaps`] is called after each change.

use super::{is_live, te_len, te_room, FaceStyle, TextEditHandle, TextStyle, MAX_TEXT_LEN};
use crate::compat::has_styled_text;
use crate::handle::RawHandle;
use crate::quickdraw::{Point, RGBColor, Rect};
use crate::strings::mstr;
use crate::sys;

/// Text of one style, up to where the next run starts.
#[derive(Clone, Debug)]
pub struct StyleRun {
    /// The first character, counted from 0.
    pub start: usize,
    pub style: TextStyle,
    /// The style's height above the baseline, and that of a line (as
    /// `font_info()` gives them for the font).
    pub ascent: i16,
    pub height: i16,
}

/// Where a line is in the window, from its top, with its gaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineBox {
    pub top: i32,
    pub height: i16,
    pub ascent: i16,
}

/// Room over and under a line, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gap {
    pub line: usize,
    pub above: i16,
    pub below: i16,
}

/// Lines that are one band of this height, for something that the program
/// draws over their text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fold {
    pub first: usize,
    pub last: usize,
    pub height: i16,
}

/// The field's style record, if it has styles.
#[inline]
fn style_record(te: sys::TEHandle) -> Option<sys::TEStyleHandle> {
    if !has_styled_text() {
        return None;
    }
    // SAFETY: a live record.
    let styles = unsafe { sys::TEGetStyleHandle(te) };
    if styles.is_null() || unsafe { (*styles).is_null() } { None } else { Some(styles) }
}

/// The heights of the field's lines, and how many there are. The pointer is
/// good until something moves memory.
#[inline]
fn heights(te: sys::TEHandle) -> Option<(*mut sys::LHElement, usize)> {
    let styles = style_record(te)?;
    // SAFETY: the tables of a live record.
    unsafe {
        let table = (**styles).lhTab;
        if table.is_null() || (*table).is_null() {
            return None;
        }
        let lines = (**te).nLines.max(0) as usize;
        let room = sys::GetHandleSize(table as sys::Handle).max(0) as usize / size_of::<sys::LHElement>();
        if lines.min(room) == 0 { None } else { Some((*table, lines.min(room))) }
    }
}

impl TextEditHandle {
    /// A new TextEdit record with styles in `window` (`TEStyleNew`); as
    /// [`create`](Self::create), and also `None` where there are none (before
    /// System 4.1, and on the 64K ROM).
    pub fn create_styled(window: &impl crate::windows::Window, dest: &Rect, view: &Rect) -> Option<TextEditHandle> {
        crate::main_thread::assert_main("textedit::TextEditHandle::create_styled");
        if !has_styled_text() || !crate::mem::has_room_for_text_edit() {
            return None;
        }
        // SAFETY: as in `create`.
        let handle = unsafe {
            sys::SetPort(window.as_ptr());
            sys::TEStyleNew(&dest.0, &view.0)
        };
        if handle.is_null() { None } else { Some(TextEditHandle(handle)) }
    }

    /// The styles of the text, in order; none for a field without styles.
    pub fn style_runs(&self) -> impl Iterator<Item = StyleRun> + '_ {
        (0..).map_while(|index| self.style_run(index))
    }

    fn style_run(&self, index: usize) -> Option<StyleRun> {
        let te = self.as_raw();
        let styles = style_record(te)?;
        // SAFETY: the tables of a live record, read within what they hold;
        // nothing here moves memory.
        unsafe {
            let record = *styles;
            if index >= (*record).nRuns.max(0) as usize {
                return None;
            }
            let run = (&raw const (*record).runs).cast::<sys::StyleRun>().add(index).read_unaligned();
            let (start, style) = (run.startChar as u16 as usize, run.styleIndex);
            // The last run is a mark after the text.
            if start >= te_len(te) || style < 0 || style >= (*record).nStyles {
                return None;
            }
            let table = (*record).styleTab;
            let style = (*table).cast::<sys::STElement>().add(style as usize).read_unaligned();
            Some(StyleRun {
                start,
                style: TextStyle {
                    font: style.stFont,
                    face: FaceStyle::from_raw(style.stFace),
                    size: style.stSize,
                    color: RGBColor::from_sys(style.stColor),
                },
                ascent: style.stAscent,
                height: style.stHeight,
            })
        }
    }

    /// Inserts text with its styles at the insertion point
    /// (`TEStyleInsert`): the first of `runs` starts at 0, and they are in
    /// the order of the text; of several with one start the last counts.
    /// Without `runs` the text gets the style of the insertion point.
    /// `false`, and nothing inserted, for `runs` in another order, in a field
    /// without styles, when it would hold more than [`MAX_TEXT_LEN`] bytes,
    /// and when the heap has no room.
    pub fn insert_styled(&self, text: &mstr, runs: &[StyleRun]) -> bool {
        const ELEMENT: usize = size_of::<sys::ScrpSTElement>();
        let (te, bytes) = (self.as_raw(), text.as_bytes());
        let len = te_len(te);
        if len + bytes.len() > MAX_TEXT_LEN || runs.len() > i16::MAX as usize || !is_live(te) || style_record(te).is_none() {
            return false;
        }
        // TextEdit takes the runs as they are, and its tables would be out of
        // order.
        if runs.first().is_some_and(|run| run.start != 0) || runs.windows(2).any(|two| two[0].start > two[1].start) {
            return false;
        }
        if bytes.is_empty() {
            return true;
        }
        if runs.is_empty() {
            // Not a scrap with no styles in it: TextEdit crashes on that.
            if !te_room(2 * (len + bytes.len())) {
                return false;
            }
            // SAFETY: a live record; the text stays ours.
            unsafe { sys::TEStyleInsert(bytes.as_ptr() as sys::Ptr, bytes.len() as i32, core::ptr::null_mut(), te) };
            return te_len(te) == len + bytes.len();
        }
        let last_of_start = |(index, run): &(usize, &StyleRun)| runs.get(index + 1).is_none_or(|next| next.start != run.start);
        let count = runs.iter().enumerate().filter(last_of_start).count();
        // Each run can come to have an element in each of TextEdit's tables.
        if !te_room(2 * (len + bytes.len()) + 4 * runs.len() * ELEMENT) {
            return false;
        }
        let Ok(mut scrap) = RawHandle::try_new_clear(2 + count * ELEMENT) else { return false };
        scrap.with_bytes_mut(|block| {
            block[..2].copy_from_slice(&(count as i16).to_be_bytes());
            let runs = runs.iter().enumerate().filter(last_of_start);
            for (place, (_, run)) in block[2..].chunks_exact_mut(ELEMENT).zip(runs) {
                let element = sys::ScrpSTElement {
                    scrpStartChar: run.start as i32,
                    scrpHeight: run.height,
                    scrpAscent: run.ascent,
                    scrpFont: run.style.font,
                    scrpFace: run.style.face.to_raw(),
                    filler: 0,
                    scrpSize: run.style.size,
                    scrpColor: run.style.color.to_sys(),
                };
                // SAFETY: `place` is as long as an element.
                unsafe { place.as_mut_ptr().cast::<sys::ScrpSTElement>().write_unaligned(element) };
            }
        });
        // SAFETY: a live record; the text and the scrap stay ours.
        unsafe {
            sys::TEStyleInsert(bytes.as_ptr() as sys::Ptr, bytes.len() as i32, scrap.as_raw() as sys::StScrpHandle, te);
        }
        te_len(te) == len + bytes.len()
    }

    /// The styles of all of the text in the form of the clipboard's `styl`,
    /// which is also what a text file keeps in its resource `styl` 128.
    /// `None` without styles or memory. The selection stays as it is.
    pub fn style_scrap(&self) -> Option<RawHandle> {
        let te = self.as_raw();
        style_record(te)?;
        // SAFETY: a live record. The call is for the selection, which is
        // changed without `TESetSelect`, so nothing of it shows.
        unsafe {
            let selection = ((**te).selStart, (**te).selEnd);
            ((**te).selStart, (**te).selEnd) = (0, (**te).teLength);
            let scrap = crate::mem::guarded(|| sys::TEGetStyleScrapHandle(te));
            ((**te).selStart, (**te).selEnd) = selection;
            RawHandle::from_raw(scrap as sys::Handle)
        }
    }

    /// The place of a character in the window: its left side, and the bottom
    /// of its line. `None` before System 4.1 and on the 64K ROM.
    pub fn point_of(&self, at: usize) -> Option<Point> {
        if !has_styled_text() {
            return None;
        }
        // SAFETY: a live record.
        let point = unsafe { sys::TEGetPoint(at.min(te_len(self.as_raw())) as i16, self.as_raw()) };
        Some(Point::new(point as i16, (point >> 16) as i16))
    }

    /// The height of all of the text, with its gaps. In a field with styles
    /// this and not [`max_scroll_offset`](Self::max_scroll_offset) is for the
    /// scroll bar.
    pub fn text_height(&self) -> i32 {
        match heights(self.as_raw()) {
            // SAFETY: a live record.
            Some(_) => unsafe { sys::TEGetHeight(i16::MAX as i32, 1, self.as_raw()) },
            None => self.line_count() as i32 * self.line_height().max(0) as i32,
        }
    }

    /// The line that a character is in, counted from 0.
    pub fn line_of(&self, at: usize) -> usize {
        // SAFETY: `lineStarts` has an element for each line, and one more.
        unsafe {
            let record = *self.as_raw();
            let lines = (*record).nLines.max(0) as usize;
            let starts = (&raw const (*record).lineStarts).cast::<i16>();
            let after = |line: &usize| starts.add(*line).read_unaligned() as u16 as usize > at;
            (1..lines).find(after).unwrap_or(lines.max(1)) - 1
        }
    }

    /// Where a line is. `None` past the last.
    pub fn line_box(&self, line: usize) -> Option<LineBox> {
        let te = self.as_raw();
        // SAFETY: a live record.
        let (top, lines) = unsafe { ((**te).destRect.top as i32, (**te).nLines.max(0) as usize) };
        let Some((table, lines)) = heights(te) else {
            let height = self.line_height();
            let ascent = unsafe { (**te).fontAscent };
            return if line < lines { Some(LineBox { top: top + line as i32 * height as i32, height, ascent }) } else { None };
        };
        if line >= lines {
            return None;
        }
        // SAFETY: within the table, and nothing here moves memory.
        let element = |line: usize| unsafe { table.add(line).read_unaligned() };
        let above: i32 = (0..line).map(|line| element(line).lhHeight as i32).sum();
        Some(LineBox { top: top + above, height: element(line).lhHeight, ascent: element(line).lhAscent })
    }

    /// Lays the text out with these folds and gaps and no others. One gap for
    /// a line at the most; what is past the last line is left out. For a
    /// field with styles; `false` for another. Draws nothing.
    ///
    /// TextEdit lays its text out again at each change, without them: call
    /// this again then.
    pub fn set_gaps(&self, folds: &[Fold], gaps: &[Gap]) -> bool {
        self.cal_text();
        let Some((table, lines)) = heights(self.as_raw()) else { return false };
        // SAFETY: only for lines within the table, and nothing here moves
        // memory.
        let change = |line: usize, change: &dyn Fn(&mut sys::LHElement)| unsafe {
            let mut element = table.add(line).read_unaligned();
            change(&mut element);
            table.add(line).write_unaligned(element);
        };
        for fold in folds.iter().filter(|fold| fold.first <= fold.last && fold.last < lines) {
            for line in fold.first..=fold.last {
                // The first has the height of all; the text of the others is
                // drawn at the end of the band.
                change(line, &|element| {
                    (element.lhHeight, element.lhAscent) =
                        if line == fold.first { (fold.height, fold.height.min(10)) } else { (0, -4) }
                });
            }
        }
        for gap in gaps.iter().filter(|gap| gap.line < lines) {
            change(gap.line, &|element| {
                element.lhHeight = element.lhHeight.saturating_add(gap.above.saturating_add(gap.below));
                element.lhAscent = element.lhAscent.saturating_add(gap.above);
            });
        }
        true
    }

    /// Keeps the selection's highlight and the insertion point out of these
    /// places of the window, in place of those before: TextEdit has them over
    /// the whole height of a line, its gap included. For a field with styles
    /// in a PowerPC program; `false` for another, and without memory.
    pub fn keep_out(&self, places: &[Rect]) -> bool {
        hooks::keep_out(self.as_raw(), places)
    }
}

/// TextEdit's hooks for the highlight and the insertion point. The places to
/// keep out of are a region in the style record's `teRefCon`, which TextEdit
/// leaves to the program.
#[cfg(target_arch = "powerpc")]
pub(super) mod hooks {
    use super::*;
    use core::ptr;
    use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};

    static HIGHLIGHT: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());
    static CARET: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());

    type Hook = unsafe extern "pascal" fn(*const sys::Rect, *mut sys::TERec);

    /// The descriptor of a hook, made once; null without memory.
    fn descriptor(made: &AtomicPtr<sys::RoutineDescriptor>, routine: Hook) -> *mut sys::RoutineDescriptor {
        // The hooks have their parameters in registers of the 68000:
        // kSpecialCaseHighHook, which is kSpecialCaseCaretHook too.
        const HOOK: u32 = 0x0F;
        const POWERPC: u8 = 1;
        if made.load(Relaxed).is_null() {
            // SAFETY: a routine with these parameters. It is kept.
            let new = unsafe { sys::NewRoutineDescriptor(core::mem::transmute::<Hook, sys::ProcPtr>(routine), HOOK as _, POWERPC) };
            made.store(new as *mut sys::RoutineDescriptor, Relaxed);
        }
        made.load(Relaxed)
    }

    /// Whether the record has the hooks: then its `teRefCon` is a region.
    fn has_hooks(record: *const sys::TERec) -> bool {
        let ours = HIGHLIGHT.load(Relaxed);
        // SAFETY: a live record. The hook is only compared.
        !ours.is_null() && unsafe { (&raw const (*record).highHook).cast::<*mut sys::RoutineDescriptor>().read_unaligned() } == ours
    }

    pub(super) fn keep_out(te: sys::TEHandle, places: &[Rect]) -> bool {
        let Some(styles) = style_record(te).filter(|_| is_live(te)) else { return false };
        // SAFETY: live records; the region is ours, from here to `forget`.
        unsafe {
            if !has_hooks(*te) {
                if places.is_empty() {
                    return true;
                }
                let (highlight, caret) = (descriptor(&HIGHLIGHT, highlight), descriptor(&CARET, caret));
                let region = crate::mem::program_alloc(ptr::null_mut(), || sys::NewRgn());
                if highlight.is_null() || caret.is_null() || region.is_null() {
                    if !region.is_null() {
                        sys::DisposeRgn(region);
                    }
                    return false;
                }
                (**styles).teRefCon = region as usize as i32;
                let record = *te;
                (&raw mut (*record).caretHook).cast::<*mut sys::RoutineDescriptor>().write_unaligned(caret);
                (&raw mut (*record).highHook).cast::<*mut sys::RoutineDescriptor>().write_unaligned(highlight);
            }
            let region = (**styles).teRefCon as usize as sys::RgnHandle;
            sys::SetEmptyRgn(region);
            let one = crate::mem::program_alloc(ptr::null_mut(), || sys::NewRgn());
            if one.is_null() {
                return places.is_empty();
            }
            for place in places {
                sys::RectRgn(one, &place.0);
                sys::UnionRgn(region, one, region);
            }
            sys::DisposeRgn(one);
        }
        true
    }

    /// Before the record is disposed of.
    #[inline]
    pub(in super::super) fn forget(te: sys::TEHandle) {
        // SAFETY: a live record; see `keep_out`.
        unsafe {
            if (*te).is_null() || !has_hooks(*te) {
                return;
            }
            let styles = sys::TEGetStyleHandle(te);
            (&raw mut (**te).highHook).cast::<*mut sys::RoutineDescriptor>().write_unaligned(ptr::null_mut());
            (&raw mut (**te).caretHook).cast::<*mut sys::RoutineDescriptor>().write_unaligned(ptr::null_mut());
            sys::DisposeRgn((**styles).teRefCon as usize as sys::RgnHandle);
            (**styles).teRefCon = 0;
        }
    }

    unsafe extern "pascal" fn highlight(rect: *const sys::Rect, field: *mut sys::TERec) {
        unsafe { invert(rect, field, true) }
    }

    unsafe extern "pascal" fn caret(rect: *const sys::Rect, field: *mut sys::TERec) {
        unsafe { invert(rect, field, false) }
    }

    /// What TextEdit does without a hook (`InvertRect`, in the highlight color
    /// for a selection), but for the places to keep out of.
    unsafe fn invert(rect: *const sys::Rect, field: *mut sys::TERec, highlight: bool) {
        // SAFETY: TextEdit calls this with a record that has the hooks, so it
        // has styles: its `txFont` to `filler` are the style handle then. All
        // is read before something moves memory (`rect` can be in the record).
        unsafe {
            let rect = rect.read_unaligned();
            let styles = (&raw const (*field).txFont).cast::<sys::TEStyleHandle>().read_unaligned();
            let region = (**styles).teRefCon as usize as sys::RgnHandle;
            let shown = crate::mem::guarded(|| sys::NewRgn());
            if highlight {
                sys::LMSetHiliteMode(sys::LMGetHiliteMode() & 0x7F);
            }
            if shown.is_null() {
                sys::InvertRect(&rect);
                return;
            }
            sys::RectRgn(shown, &rect);
            sys::DiffRgn(shown, region, shown);
            sys::InvertRgn(shown);
            sys::DisposeRgn(shown);
        }
    }
}

/// The hooks take their parameters in registers, for which a 68k program would
/// need assembly.
#[cfg(not(target_arch = "powerpc"))]
pub(super) mod hooks {
    use super::*;

    #[inline]
    pub(super) fn keep_out(_te: sys::TEHandle, _places: &[Rect]) -> bool {
        false
    }

    #[inline(always)]
    pub(in super::super) fn forget(_te: sys::TEHandle) {}
}
