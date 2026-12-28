use super::*;

/// Client rectangle of the always-visible title-bar lock button on the right edge of a fence.
pub(crate) fn lock_button_rect(client_w: i32) -> RECT {
    let w = sc(20);
    let right = client_w - sc(TITLE_INSET);
    RECT { left: (right - w).max(0), top: sc(4), right, bottom: title_h() - sc(4) }
}

pub(crate) fn is_fence_locked(i: usize) -> bool {
    FENCES.lock().ok().is_some_and(|f| f.get(i).is_some_and(|f| f.locked))
}

pub(crate) unsafe fn toggle_fence_lock(h: HWND, i: usize) {
    if let Ok(mut f) = FENCES.lock() {
        if let Some(f) = f.get_mut(i) { f.locked = !f.locked; }
    }
    save();
    unsafe { InvalidateRect(h, ptr::null(), 0); }
}

pub(crate) unsafe fn start_fence_move(h: HWND, pt: POINT) {
    unsafe {
        let mut sp = pt; ClientToScreen(h, &mut sp);
        let mut origin = POINT { x: 0, y: 0 }; ClientToScreen(h, &mut origin);
        *TRACK.lock().unwrap_or_else(|e| e.into_inner()) = Some((h as isize, 0, sp.x, sp.y, origin.x, origin.y, 0));
        SetCapture(h);
    }
}

/// Left press on blank fence body: moves the fence when unlocked, or starts marquee selection when locked.
pub(crate) unsafe fn handle_blank_body_down(h: HWND, i: usize, pt: POINT, lp: LPARAM) {
    clear_selections();
    unsafe {
        if !is_fence_locked(i) {
            start_fence_move(h, pt);
            trace(&format!("fence{i} down background -> move start ({},{})", pt.x, pt.y));
        } else {
            let start = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
            *MARQUEE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Marquee { fence: i, start, current: start });
            SetCapture(h);
            trace(&format!("fence{i} down background -> marquee start ({},{})", start.x, start.y));
        }
        InvalidateRect(h, ptr::null(), 0);
    }
}
