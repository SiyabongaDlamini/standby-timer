use crate::render::render_standby;
use crate::state::{Action, AlarmTone, AppState, FocusSubmode, SizePreset, ViewMode};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameVibrantDark, NSApplication,
    NSApplicationActivationPolicy, NSColor, NSControlStateValueOff, NSControlStateValueOn,
    NSEvent, NSMenu, NSMenuItem, NSPanel, NSScreen, NSSound, NSStatusBar, NSStatusItem,
    NSTrackingArea, NSTrackingAreaOptions, NSView, NSVisualEffectBlendingMode,
    NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{
    NSDefaultRunLoopMode, NSObject, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes, NSString,
    NSTimer,
};
use std::cell::RefCell;

// macOS NSStatusWindowLevel = 25 (floats above normal apps, floating palettes, and full-screen apps)
const STANDBY_WINDOW_LEVEL: isize = 25;

#[derive(Default)]
struct DragState {
    dragging: bool,
    start_mouse: CGPoint,
    start_origin: CGPoint,
    scroll_accum_y: f64,
    scroll_accum_x: f64,
}

pub struct StandByPanelIvars;

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "StandByPanel"]
    #[ivars = StandByPanelIvars]
    pub struct StandByPanel;

    impl StandByPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

impl StandByPanel {
    pub fn new(mtm: MainThreadMarker, frame: CGRect) -> Retained<Self> {
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let this = mtm.alloc::<Self>().set_ivars(StandByPanelIvars);
        let panel: Retained<Self> = unsafe {
            msg_send![
                super(this),
                initWithContentRect: frame,
                styleMask: style,
                backing: objc2_app_kit::NSBackingStoreType::Buffered,
                defer: false
            ]
        };

        panel.setLevel(STANDBY_WINDOW_LEVEL);
        panel.setFloatingPanel(true);
        panel.setHidesOnDeactivate(false);
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);
        panel.setMovableByWindowBackground(false);
        panel.setIgnoresMouseEvents(false);
        panel.setAcceptsMouseMovedEvents(true);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary,
        );

        panel
    }
}

pub struct StandByViewIvars {
    state: RefCell<AppState>,
    drag: RefCell<DragState>,
    tracking_area: RefCell<Option<Retained<NSTrackingArea>>>,
    alarm_sound: RefCell<Option<Retained<NSSound>>>,
    alarm_sound_tone: RefCell<Option<AlarmTone>>,
    preview_sound: RefCell<Option<Retained<NSSound>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "StandByView"]
    #[ivars = StandByViewIvars]
    pub struct StandByView;

    impl StandByView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty_rect: CGRect) {
            let bounds = self.bounds();
            let mut state = self.ivars().state.borrow_mut();
            render_standby(&mut state, bounds.size.width, bounds.size.height);
        }

        #[unsafe(method(updateTrackingAreas))]
        fn update_tracking_areas(&self) {
            unsafe {
                let _: () = msg_send![super(self), updateTrackingAreas];
            }
            if let Some(old) = self.ivars().tracking_area.borrow_mut().take() {
                self.removeTrackingArea(&old);
            }
            let opts = NSTrackingAreaOptions::MouseEnteredAndExited
                | NSTrackingAreaOptions::MouseMoved
                | NSTrackingAreaOptions::ActiveAlways
                | NSTrackingAreaOptions::InVisibleRect;
            let area = unsafe {
                NSTrackingArea::initWithRect_options_owner_userInfo(
                    NSTrackingArea::alloc(),
                    self.bounds(),
                    opts,
                    Some(self),
                    None,
                )
            };
            self.addTrackingArea(&area);
            *self.ivars().tracking_area.borrow_mut() = Some(area);
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, event: &NSEvent) {
            let pt = self.convertPoint_fromView(event.locationInWindow(), None);
            {
                let mut st = self.ivars().state.borrow_mut();
                st.is_hovered = true;
                st.cursor_x = pt.x;
                st.cursor_y = pt.y;
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            {
                let mut st = self.ivars().state.borrow_mut();
                st.is_hovered = false;
                st.cursor_x = -1.0;
                st.cursor_y = -1.0;
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            let pt = self.convertPoint_fromView(event.locationInWindow(), None);
            {
                let mut st = self.ivars().state.borrow_mut();
                st.is_hovered = true;
                st.cursor_x = pt.x;
                st.cursor_y = pt.y;
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            let pt = self.convertPoint_fromView(event.locationInWindow(), None);
            let hit = {
                let mut st = self.ivars().state.borrow_mut();
                st.cursor_x = pt.x;
                st.cursor_y = pt.y;
                st.hit_test(pt.x, pt.y)
            };

            if let Some(action) = hit {
                self.perform_action(action);
                return;
            }

            // Start smooth free-drag anywhere on the widget glass
            if let Some(win) = self.window() {
                let mut drag = self.ivars().drag.borrow_mut();
                drag.dragging = true;
                drag.start_mouse = NSEvent::mouseLocation();
                drag.start_origin = win.frame().origin;
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, _event: &NSEvent) {
            let (dragging, start_mouse, start_origin) = {
                let d = self.ivars().drag.borrow();
                (d.dragging, d.start_mouse, d.start_origin)
            };
            if !dragging {
                return;
            }
            if let Some(win) = self.window() {
                let cur = NSEvent::mouseLocation();
                let new_origin = CGPoint::new(
                    start_origin.x + (cur.x - start_mouse.x),
                    start_origin.y + (cur.y - start_mouse.y),
                );
                win.setFrameOrigin(new_origin);
            }
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _event: &NSEvent) {
            let was_dragging = {
                let mut d = self.ivars().drag.borrow_mut();
                let w = d.dragging;
                d.dragging = false;
                w
            };
            if was_dragging {
                if let Some(win) = self.window() {
                    let origin = win.frame().origin;
                    let mut st = self.ivars().state.borrow_mut();
                    st.config.window_x = Some(origin.x);
                    st.config.window_y = Some(origin.y);
                    st.config.save();
                }
            }
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            let dx = event.scrollingDeltaX();
            let dy = event.scrollingDeltaY();
            let pt = self.convertPoint_fromView(event.locationInWindow(), None);
            let w = self.bounds().size.width;

            let threshold = if event.hasPreciseScrollingDeltas() { 26.0 } else { 1.5 };
            let mut action: Option<Action> = None;

            {
                let mut d = self.ivars().drag.borrow_mut();
                d.scroll_accum_x += dx;
                d.scroll_accum_y += dy;

                if d.scroll_accum_x.abs() >= threshold && d.scroll_accum_x.abs() > d.scroll_accum_y.abs() {
                    let next = d.scroll_accum_x < 0.0;
                    d.scroll_accum_x = 0.0;
                    d.scroll_accum_y = 0.0;
                    let st = self.ivars().state.borrow();
                    let next_view = if next {
                        st.config.view_mode.next()
                    } else {
                        st.config.view_mode.prev()
                    };
                    action = Some(Action::SetView(next_view));
                } else if d.scroll_accum_y.abs() >= threshold {
                    let down = d.scroll_accum_y > 0.0;
                    d.scroll_accum_y = 0.0;
                    d.scroll_accum_x = 0.0;
                    let st = self.ivars().state.borrow();
                    action = match st.config.view_mode {
                        ViewMode::Widgets => {
                            if pt.x < w * 0.5 {
                                let lw = if down { st.config.left_widget.next() } else { st.config.left_widget.prev() };
                                Some(Action::SetLeftWidget(lw.index()))
                            } else {
                                let rw = if down { st.config.right_widget.next() } else { st.config.right_widget.prev() };
                                Some(Action::SetRightWidget(rw.index()))
                            }
                        }
                        ViewMode::Clock => {
                            let cf = if down { st.config.clock_face.next() } else { st.config.clock_face.prev() };
                            Some(Action::SetClockFace(cf.index()))
                        }
                        ViewMode::Focus => {
                            if st.config.focus_submode == FocusSubmode::Timer {
                                Some(Action::TimerAdjust(if down { 60 } else { -60 }))
                            } else {
                                None
                            }
                        }
                    };
                }
            }

            if let Some(act) = action {
                self.perform_action(act);
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let key_code = event.keyCode();
            let chars = event.charactersIgnoringModifiers().map(|s| s.to_string()).unwrap_or_default();

            let action = match key_code {
                49 => {
                    // Space: stop ringing alarm, or toggle active timer/stopwatch
                    let st = self.ivars().state.borrow();
                    if st.timer_finished {
                        Some(Action::TimerToggle)
                    } else if st.config.view_mode == ViewMode::Focus && st.config.focus_submode == FocusSubmode::Stopwatch {
                        Some(Action::StopwatchToggle)
                    } else if st.config.view_mode == ViewMode::Widgets && st.config.right_widget == crate::state::RightWidget::Stopwatch {
                        Some(Action::StopwatchToggle)
                    } else {
                        Some(Action::TimerToggle)
                    }
                }
                53 => {
                    // Escape: stop ringing alarm if active, otherwise hide window
                    if self.ivars().state.borrow().timer_finished {
                        Some(Action::TimerReset)
                    } else {
                        Some(Action::HideWindow)
                    }
                }
                123 => Some(Action::SetView(self.ivars().state.borrow().config.view_mode.prev())), // Left
                124 => Some(Action::SetView(self.ivars().state.borrow().config.view_mode.next())), // Right
                125 | 126 => {
                    let st = self.ivars().state.borrow();
                    let next = key_code == 125;
                    match st.config.view_mode {
                        ViewMode::Clock => Some(Action::SetClockFace(
                            if next { st.config.clock_face.next() } else { st.config.clock_face.prev() }.index()
                        )),
                        ViewMode::Widgets => Some(Action::SetRightWidget(
                            if next { st.config.right_widget.next() } else { st.config.right_widget.prev() }.index()
                        )),
                        ViewMode::Focus => Some(Action::TimerAdjust(if next { -300 } else { 300 })),
                    }
                }
                _ => match chars.to_lowercase().as_str() {
                    "n" => Some(Action::ToggleNightMode),
                    "c" => Some(Action::CycleAccent),
                    "t" => Some(Action::CycleOpacity),
                    "r" => {
                        let st = self.ivars().state.borrow();
                        if st.config.view_mode == ViewMode::Focus && st.config.focus_submode == FocusSubmode::Stopwatch {
                            Some(Action::StopwatchReset)
                        } else {
                            Some(Action::TimerReset)
                        }
                    }
                    "s" => Some(Action::ToggleSound),
                    "h" => Some(Action::HideWindow),
                    "1" => {
                        self.ivars().state.borrow_mut().config.size_preset = SizePreset::Compact;
                        self.ivars().state.borrow_mut().pending_resize = true;
                        self.ivars().state.borrow().config.save();
                        self.apply_pending_window_ops();
                        self.setNeedsDisplay(true);
                        None
                    }
                    "2" => {
                        self.ivars().state.borrow_mut().config.size_preset = SizePreset::Standard;
                        self.ivars().state.borrow_mut().pending_resize = true;
                        self.ivars().state.borrow().config.save();
                        self.apply_pending_window_ops();
                        self.setNeedsDisplay(true);
                        None
                    }
                    "3" => {
                        self.ivars().state.borrow_mut().config.size_preset = SizePreset::Large;
                        self.ivars().state.borrow_mut().pending_resize = true;
                        self.ivars().state.borrow().config.save();
                        self.apply_pending_window_ops();
                        self.setNeedsDisplay(true);
                        None
                    }
                    _ => None,
                },
            };

            if let Some(act) = action {
                self.perform_action(act);
            }
        }

        #[unsafe(method(onTick:))]
        fn on_tick(&self, _timer: &NSTimer) {
            self.ivars().state.borrow_mut().tick();
            self.sync_alarm_sound();
            self.apply_pending_window_ops();
            self.setNeedsDisplay(true);
        }
    }
);

impl StandByView {
    pub fn new(mtm: MainThreadMarker, frame: CGRect, state: AppState) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(StandByViewIvars {
            state: RefCell::new(state),
            drag: RefCell::new(DragState::default()),
            tracking_area: RefCell::new(None),
            alarm_sound: RefCell::new(None),
            alarm_sound_tone: RefCell::new(None),
            preview_sound: RefCell::new(None),
        });
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setAutoresizingMask(
            objc2_app_kit::NSAutoresizingMaskOptions::ViewWidthSizable
                | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        view
    }

    /// Loads an authentic Apple iPhone/macOS alarm tone from macOS ToneLibrary via AppKit NSSound,
    /// falling back gracefully to system Glass if ToneLibrary paths are unavailable.
    fn load_tone_sound(tone: AlarmTone, loops: bool) -> Option<Retained<NSSound>> {
        for path in tone.candidate_paths() {
            if std::path::Path::new(path).exists() {
                let ns_path = NSString::from_str(path);
                if let Some(sound) =
                    NSSound::initWithContentsOfFile_byReference(NSSound::alloc(), &ns_path, true)
                {
                    sound.setLoops(loops);
                    return Some(sound);
                }
            }
        }
        let fallback = NSString::from_str("Glass");
        let sound = NSSound::soundNamed(&fallback)?;
        sound.setLoops(loops);
        Some(sound)
    }

    pub fn stop_alarm_sound(&self) {
        if let Some(sound) = self.ivars().alarm_sound.borrow_mut().take() {
            sound.stop();
        }
        *self.ivars().alarm_sound_tone.borrow_mut() = None;
        if let Some(preview) = self.ivars().preview_sound.borrow_mut().take() {
            preview.stop();
        }
    }

    pub fn preview_alarm_tone(&self, tone: AlarmTone) {
        // Stop any previous preview
        if let Some(old) = self.ivars().preview_sound.borrow_mut().take() {
            old.stop();
        }
        // Only play a one-shot preview if the main alarm isn't already actively ringing
        let (ringing, sound_on) = {
            let st = self.ivars().state.borrow();
            (st.is_alarm_ringing(), st.config.sound_enabled)
        };
        if !ringing && sound_on {
            if let Some(sound) = Self::load_tone_sound(tone, false) {
                sound.play();
                *self.ivars().preview_sound.borrow_mut() = Some(sound);
            }
        }
    }

    /// Keeps AppKit NSSound continuously looping while the timer is finished & unmuted,
    /// and silences it immediately when stopped, reset, or muted.
    pub fn sync_alarm_sound(&self) {
        let (should_ring, tone) = {
            let st = self.ivars().state.borrow();
            (st.is_alarm_ringing(), st.config.alarm_tone)
        };

        if should_ring {
            // Stop any one-shot preview so it never overlaps the real alarm
            if let Some(preview) = self.ivars().preview_sound.borrow_mut().take() {
                preview.stop();
            }

            let mut current = self.ivars().alarm_sound.borrow_mut();
            let mut current_tone = self.ivars().alarm_sound_tone.borrow_mut();
            let need_reload = current.is_none() || *current_tone != Some(tone);

            if need_reload {
                if let Some(old) = current.take() {
                    old.stop();
                }
                if let Some(sound) = Self::load_tone_sound(tone, true) {
                    sound.play();
                    *current = Some(sound);
                    *current_tone = Some(tone);
                }
            } else if let Some(ref sound) = *current {
                // Safety net in case a codec or OS audio interruption stops looping
                if !sound.isPlaying() {
                    sound.setCurrentTime(0.0);
                    sound.play();
                }
            }
        } else {
            let mut current = self.ivars().alarm_sound.borrow_mut();
            if let Some(sound) = current.take() {
                sound.stop();
            }
            *self.ivars().alarm_sound_tone.borrow_mut() = None;
        }
    }

    pub fn perform_action(&self, action: Action) {
        self.ivars().state.borrow_mut().apply_action(action);
        self.sync_alarm_sound();
        self.apply_pending_window_ops();
        self.setNeedsDisplay(true);
    }

    /// Renders a solid rounded-rectangle mask image so NSVisualEffectView clips behind-window blur & shadow cleanly with ZERO outer rectangular box.
    fn make_rounded_mask_image(w: f64, h: f64, radius: f64) -> Retained<objc2_app_kit::NSImage> {
        use objc2_app_kit::{NSBezierPath, NSBitmapImageRep, NSColor, NSGraphicsContext, NSImage};
        let scale = 2.0f64;
        let pw = (w * scale).round() as isize;
        let ph = (h * scale).round() as isize;
        let color_space = unsafe { objc2_app_kit::NSCalibratedRGBColorSpace };
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                pw,
                ph,
                8,
                4,
                true,
                false,
                color_space,
                0,
                0,
            )
        }
        .expect("mask bitmap rep");
        rep.setSize(CGSize::new(w, h));

        if let Some(base_ctx) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep) {
            let cg = base_ctx.CGContext();
            let ctx = NSGraphicsContext::graphicsContextWithCGContext_flipped(&cg, true);
            ctx.saveGraphicsState();
            NSGraphicsContext::setCurrentContext(Some(&ctx));
            objc2_core_graphics::CGContext::translate_ctm(Some(&cg), 0.0, h);
            objc2_core_graphics::CGContext::scale_ctm(Some(&cg), 1.0, -1.0);

            NSColor::blackColor().setFill();
            let rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w, h));
            let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius);
            path.fill();

            ctx.restoreGraphicsState();
            NSGraphicsContext::setCurrentContext(None);
        }

        let img = NSImage::initWithSize(NSImage::alloc(), CGSize::new(w, h));
        img.addRepresentation(&rep);
        img
    }

    fn apply_pending_window_ops(&self) {
        let (resize_to, should_show, should_hide) = {
            let mut st = self.ivars().state.borrow_mut();
            let r = if st.pending_resize {
                st.pending_resize = false;
                Some(st.config.size_preset.dimensions())
            } else {
                None
            };
            let s = st.pending_show;
            st.pending_show = false;
            let h = st.pending_hide;
            st.pending_hide = false;
            (r, s, h)
        };

        if let Some((nw, nh)) = resize_to {
            if let Some(win) = self.window() {
                let old = win.frame();
                let new_x = old.origin.x + (old.size.width - nw);
                let new_y = old.origin.y + (old.size.height - nh);
                let new_frame = CGRect::new(CGPoint::new(new_x, new_y), CGSize::new(nw, nh));
                win.setFrame_display_animate(new_frame, true, true);

                let scale = (nh / 212.0).clamp(0.76, 1.32);
                let radius = (32.0 * scale).clamp(24.0, 38.0);
                if let Some(content) = win.contentView() {
                    if let Some(layer) = content.layer() {
                        layer.setCornerRadius(radius);
                    }
                    let mask = Self::make_rounded_mask_image(nw, nh, radius);
                    unsafe {
                        let _: () = msg_send![&*content, setMaskImage: &*mask];
                    }
                }
                win.invalidateShadow();

                let mut st = self.ivars().state.borrow_mut();
                st.config.window_x = Some(new_x);
                st.config.window_y = Some(new_y);
                st.config.save();
            }
        }

        if should_show {
            if let Some(win) = self.window() {
                win.orderFrontRegardless();
            }
        }

        if should_hide {
            if let Some(win) = self.window() {
                win.orderOut(None);
            }
        }
    }

    pub fn reset_position_top_right(&self, mtm: MainThreadMarker) {
        if let Some(win) = self.window() {
            let frame = win.frame();
            let origin = default_top_right_origin(mtm, frame.size.width, frame.size.height);
            win.setFrameOrigin(origin);
            win.orderFrontRegardless();
            let mut st = self.ivars().state.borrow_mut();
            st.config.window_x = Some(origin.x);
            st.config.window_y = Some(origin.y);
            st.config.save();
        }
    }
}

pub struct MenuHandlerIvars {
    panel: Retained<StandByPanel>,
    view: Retained<StandByView>,
    tone_items: RefCell<Vec<(AlarmTone, Retained<NSMenuItem>)>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "StandByMenuHandler"]
    #[ivars = MenuHandlerIvars]
    pub struct MenuHandler;

    unsafe impl NSObjectProtocol for MenuHandler {}

    impl MenuHandler {
        #[unsafe(method(toggleShow:))]
        fn toggle_show(&self, _sender: Option<&AnyObject>) {
            let panel = &self.ivars().panel;
            if panel.isVisible() {
                panel.orderOut(None);
            } else {
                panel.orderFrontRegardless();
            }
        }

        #[unsafe(method(showWidgets:))]
        fn show_widgets(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::SetView(ViewMode::Widgets));
        }

        #[unsafe(method(showClock:))]
        fn show_clock(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::SetView(ViewMode::Clock));
        }

        #[unsafe(method(showFocus:))]
        fn show_focus(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::SetView(ViewMode::Focus));
        }

        #[unsafe(method(toggleTimer:))]
        fn toggle_timer(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::TimerToggle);
        }

        #[unsafe(method(toggleNightMode:))]
        fn toggle_night_mode(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::ToggleNightMode);
        }

        #[unsafe(method(cycleOpacity:))]
        fn cycle_opacity(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::CycleOpacity);
        }

        #[unsafe(method(cycleSize:))]
        fn cycle_size(&self, _sender: Option<&AnyObject>) {
            self.ivars().panel.orderFrontRegardless();
            self.ivars().view.perform_action(Action::CycleSize);
        }

        #[unsafe(method(resetPosition:))]
        fn reset_position(&self, _sender: Option<&AnyObject>) {
            let mtm = MainThreadMarker::from(self);
            self.ivars().view.reset_position_top_right(mtm);
        }

        #[unsafe(method(selectToneRadial:))]
        fn select_tone_radial(&self, _sender: Option<&AnyObject>) {
            self.select_tone(AlarmTone::Radial);
        }

        #[unsafe(method(selectToneRadar:))]
        fn select_tone_radar(&self, _sender: Option<&AnyObject>) {
            self.select_tone(AlarmTone::Radar);
        }

        #[unsafe(method(selectToneReflection:))]
        fn select_tone_reflection(&self, _sender: Option<&AnyObject>) {
            self.select_tone(AlarmTone::Reflection);
        }

        #[unsafe(method(selectToneAlarm:))]
        fn select_tone_alarm(&self, _sender: Option<&AnyObject>) {
            self.select_tone(AlarmTone::Alarm);
        }

        #[unsafe(method(selectToneBeacon:))]
        fn select_tone_beacon(&self, _sender: Option<&AnyObject>) {
            self.select_tone(AlarmTone::Beacon);
        }

        #[unsafe(method(quitApp:))]
        fn quit_app(&self, _sender: Option<&AnyObject>) {
            self.ivars().view.stop_alarm_sound();
            let mtm = MainThreadMarker::from(self);
            let app = NSApplication::sharedApplication(mtm);
            app.terminate(None);
        }
    }
);

impl MenuHandler {
    fn new(mtm: MainThreadMarker, panel: Retained<StandByPanel>, view: Retained<StandByView>) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(MenuHandlerIvars {
            panel,
            view,
            tone_items: RefCell::new(Vec::new()),
        });
        unsafe { msg_send![super(this), init] }
    }

    fn set_tone_items(&self, items: Vec<(AlarmTone, Retained<NSMenuItem>)>) {
        *self.ivars().tone_items.borrow_mut() = items;
        self.refresh_tone_checkmarks();
    }

    fn refresh_tone_checkmarks(&self) {
        let active = self.ivars().view.ivars().state.borrow().config.alarm_tone;
        for (tone, item) in self.ivars().tone_items.borrow().iter() {
            item.setState(if *tone == active {
                NSControlStateValueOn
            } else {
                NSControlStateValueOff
            });
        }
    }

    fn select_tone(&self, tone: AlarmTone) {
        self.ivars().view.perform_action(Action::SetAlarmTone(tone));
        self.refresh_tone_checkmarks();
        self.ivars().view.preview_alarm_tone(tone);
    }
}

fn default_top_right_origin(mtm: MainThreadMarker, w: f64, h: f64) -> CGPoint {
    if let Some(screen) = NSScreen::mainScreen(mtm) {
        let vis = screen.visibleFrame();
        CGPoint::new(
            vis.origin.x + vis.size.width - w - 24.0,
            vis.origin.y + vis.size.height - h - 24.0,
        )
    } else {
        CGPoint::new(800.0, 600.0)
    }
}

fn add_menu_item(
    mtm: MainThreadMarker,
    menu: &NSMenu,
    title: &str,
    action: objc2::runtime::Sel,
    target: &MenuHandler,
) {
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc::<NSMenuItem>(),
            &NSString::from_str(title),
            Some(action),
            &NSString::from_str(""),
        )
    };
    unsafe {
        item.setTarget(Some(target));
    }
    menu.addItem(&item);
}

pub fn run_app() {
    let mtm = MainThreadMarker::new().expect("StandBy Timer must run on the main thread");
    let app = NSApplication::sharedApplication(mtm);

    // Accessory policy: floats smoothly over all apps and full-screen Spaces without cluttering the Dock
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let state = AppState::new();
    let (w, h) = state.config.size_preset.dimensions();
    let origin = match (state.config.window_x, state.config.window_y) {
        (Some(x), Some(y)) => CGPoint::new(x, y),
        _ => default_top_right_origin(mtm, w, h),
    };
    let frame = CGRect::new(origin, CGSize::new(w, h));

    let panel = StandByPanel::new(mtm, frame);

    // Authentic Apple frosted translucent dark glass using NSVisualEffectView + continuous squircle corner curve
    let vfx = NSVisualEffectView::initWithFrame(
        mtm.alloc::<NSVisualEffectView>(),
        CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w, h)),
    );
    vfx.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    vfx.setMaterial(NSVisualEffectMaterial::HUDWindow);
    vfx.setState(NSVisualEffectState::Active);
    vfx.setWantsLayer(true);

    if let Some(dark_app) = unsafe { NSAppearance::appearanceNamed(NSAppearanceNameVibrantDark) } {
        vfx.setAppearance(Some(&dark_app));
    }

    if let Some(layer) = vfx.layer() {
        let scale = (h / 212.0).clamp(0.76, 1.32);
        let radius = (32.0 * scale).clamp(24.0, 38.0);
        layer.setCornerRadius(radius);
        layer.setMasksToBounds(true);
        let curve = NSString::from_str("continuous");
        unsafe {
            let _: () = msg_send![&*layer, setCornerCurve: &*curve];
        }
        // Set exact rounded-rect maskImage so macOS WindowServer clips behind-window blur & shadow cleanly (ZERO square outer box!)
        let mask = StandByView::make_rounded_mask_image(w, h, radius);
        vfx.setMaskImage(Some(&mask));
    }

    let standby_view = StandByView::new(
        mtm,
        CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w, h)),
        state,
    );
    vfx.addSubview(&standby_view);
    panel.setContentView(Some(&vfx));
    panel.invalidateShadow();

    // Menu bar status item (zero emojis, clean minimalist "StandBy" label)
    let status_bar = NSStatusBar::systemStatusBar();
    let status_item: Retained<NSStatusItem> = status_bar.statusItemWithLength(-1.0);
    if let Some(btn) = status_item.button(mtm) {
        btn.setTitle(&NSString::from_str("StandBy"));
    }

    let handler = MenuHandler::new(mtm, panel.clone(), standby_view.clone());
    let menu = NSMenu::new(mtm);
    add_menu_item(mtm, &menu, "Show / Hide StandBy", sel!(toggleShow:), &handler);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add_menu_item(mtm, &menu, "Widgets View", sel!(showWidgets:), &handler);
    add_menu_item(mtm, &menu, "Clock Faces", sel!(showClock:), &handler);
    add_menu_item(mtm, &menu, "Focus Timer", sel!(showFocus:), &handler);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add_menu_item(mtm, &menu, "Start / Pause / Stop Timer", sel!(toggleTimer:), &handler);

    // Native Apple ToneLibrary alarm sound submenu
    let tone_menu = NSMenu::new(mtm);
    let tone_specs = [
        (AlarmTone::Radial, sel!(selectToneRadial:)),
        (AlarmTone::Radar, sel!(selectToneRadar:)),
        (AlarmTone::Reflection, sel!(selectToneReflection:)),
        (AlarmTone::Alarm, sel!(selectToneAlarm:)),
        (AlarmTone::Beacon, sel!(selectToneBeacon:)),
    ];
    let mut tone_items = Vec::with_capacity(tone_specs.len());
    for (tone, action_sel) in tone_specs {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                mtm.alloc::<NSMenuItem>(),
                &NSString::from_str(tone.label()),
                Some(action_sel),
                &NSString::from_str(""),
            )
        };
        unsafe {
            item.setTarget(Some(&handler));
        }
        tone_menu.addItem(&item);
        tone_items.push((tone, item));
    }
    handler.set_tone_items(tone_items);
    let tone_parent = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc::<NSMenuItem>(),
            &NSString::from_str("Alarm Sound"),
            None,
            &NSString::from_str(""),
        )
    };
    tone_parent.setSubmenu(Some(&tone_menu));
    menu.addItem(&tone_parent);

    add_menu_item(mtm, &menu, "Toggle Night Mode", sel!(toggleNightMode:), &handler);
    add_menu_item(mtm, &menu, "Cycle Glass Opacity", sel!(cycleOpacity:), &handler);
    add_menu_item(mtm, &menu, "Cycle Widget Size", sel!(cycleSize:), &handler);
    add_menu_item(mtm, &menu, "Reset Position", sel!(resetPosition:), &handler);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add_menu_item(mtm, &menu, "Quit StandBy", sel!(quitApp:), &handler);
    status_item.setMenu(Some(&menu));

    // 20 Hz UI/clock/timer refresh loop on CommonModes (runs smoothly even while dragging or menu open)
    let timer = unsafe {
        NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
            0.05,
            &standby_view,
            sel!(onTick:),
            None,
            true,
        )
    };
    let run_loop = NSRunLoop::currentRunLoop();
    unsafe {
        run_loop.addTimer_forMode(&timer, NSDefaultRunLoopMode);
        run_loop.addTimer_forMode(&timer, NSRunLoopCommonModes);
    }

    // Keep strong references alive for the app lifetime
    let _keep_alive = (status_item, handler, timer, panel.clone());

    panel.orderFrontRegardless();
    app.run();
}

/// Renders 2x Retina PNG previews of every StandBy mode & Night Mode for visual inspection.
pub fn render_previews(out_dir: &str) {
    use crate::state::{AccentTheme, ClockFace, LeftWidget, RightWidget};
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSGraphicsContext, NSColorSpaceName};
    use objc2_foundation::NSDictionary;

    let mtm = MainThreadMarker::new().expect("Must run on main thread");
    let _app = NSApplication::sharedApplication(mtm);
    let _ = std::fs::create_dir_all(out_dir);

    let (w, h) = SizePreset::Standard.dimensions();
    let scale = 2.0f64;
    let pw = (w * scale) as isize;
    let ph = (h * scale) as isize;

    let scenarios: Vec<(&str, Box<dyn Fn(&mut AppState)>)> = vec![
        ("widgets-default", Box::new(|s| {
            s.config.view_mode = ViewMode::Widgets;
            s.config.left_widget = LeftWidget::AnalogClock;
            s.config.right_widget = RightWidget::FocusTimer;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.timer_running = true;
            s.timer_remaining_ms = 18 * 60 * 1000 + 42_000;
            s.hover_alpha = 0.0;
        })),
        ("widgets-calendar-hover", Box::new(|s| {
            s.config.view_mode = ViewMode::Widgets;
            s.config.left_widget = LeftWidget::DigitalClock;
            s.config.right_widget = RightWidget::Calendar;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.hover_alpha = 1.0;
        })),
        ("timer-standby", Box::new(|s| {
            s.config.view_mode = ViewMode::Focus;
            s.config.focus_submode = FocusSubmode::Timer;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.config.focused_today_secs = 4920;
            s.timer_running = true;
            s.timer_remaining_ms = 16 * 60 * 1000 + 35_000;
            s.hover_alpha = 0.0;
        })),
        ("timer-hover-presets", Box::new(|s| {
            s.config.view_mode = ViewMode::Focus;
            s.config.focus_submode = FocusSubmode::Timer;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.config.focused_today_secs = 4920;
            s.timer_running = true;
            s.timer_remaining_ms = 16 * 60 * 1000 + 35_000;
            s.hover_alpha = 1.0;
        })),
        ("clock-digital-live", Box::new(|s| {
            s.config.view_mode = ViewMode::Clock;
            s.config.clock_face = ClockFace::Digital;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.timer_running = true;
            s.timer_remaining_ms = 24 * 60 * 1000 + 15_000;
            s.hover_alpha = 0.0;
        })),
        ("clock-float", Box::new(|s| {
            s.config.view_mode = ViewMode::Clock;
            s.config.clock_face = ClockFace::Float;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.hover_alpha = 0.0;
        })),
        ("clock-analog", Box::new(|s| {
            s.config.view_mode = ViewMode::Clock;
            s.config.clock_face = ClockFace::Analog;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.hover_alpha = 0.0;
        })),
        ("clock-world", Box::new(|s| {
            s.config.view_mode = ViewMode::Clock;
            s.config.clock_face = ClockFace::World;
            s.config.night_mode = false;
            s.config.accent = AccentTheme::Amber;
            s.config.opacity = 0.94;
            s.hover_alpha = 0.0;
        })),
        ("night-mode", Box::new(|s| {
            s.config.view_mode = ViewMode::Clock;
            s.config.clock_face = ClockFace::Solar;
            s.config.night_mode = true;
            s.config.opacity = 0.94;
            s.hover_alpha = 0.0;
        })),
    ];

    for (name, setup) in scenarios {
        let mut st = AppState::new();
        setup(&mut st);

        let color_space: &NSColorSpaceName = unsafe { objc2_app_kit::NSCalibratedRGBColorSpace };
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                pw,
                ph,
                8,
                4,
                true,
                false,
                color_space,
                0,
                0,
            )
        }.expect("bitmap rep");
        rep.setSize(CGSize::new(w, h));

        if let Some(base_ctx) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep) {
            let cg = base_ctx.CGContext();
            let flipped_ctx = NSGraphicsContext::graphicsContextWithCGContext_flipped(&cg, true);
            flipped_ctx.saveGraphicsState();
            NSGraphicsContext::setCurrentContext(Some(&flipped_ctx));

            // Flip CG CTM to match flipped NSView coordinate space
            objc2_core_graphics::CGContext::translate_ctm(Some(&cg), 0.0, h);
            objc2_core_graphics::CGContext::scale_ctm(Some(&cg), 1.0, -1.0);

            render_standby(&mut st, w, h);

            flipped_ctx.restoreGraphicsState();
            NSGraphicsContext::setCurrentContext(None);
        }

        let props: Retained<NSDictionary<objc2_app_kit::NSBitmapImageRepPropertyKey, AnyObject>> =
            NSDictionary::new();
        if let Some(png) = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &props) } {
            let path = format!("{}/{}.png", out_dir, name);
            let bytes = unsafe { png.as_bytes_unchecked() };
            let _ = std::fs::write(&path, bytes);
        }
    }
}

/// Renders a 1024x1024 Apple-style StandBy macOS app icon PNG for bundling into AppIcon.icns.
pub fn render_app_icon(out_path: &str) {
    use crate::icons::*;
    use crate::theme::Rgba;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSColorSpaceName, NSGraphicsContext};
    use objc2_foundation::NSDictionary;
    use std::f64::consts::{FRAC_PI_2, TAU};

    let mtm = MainThreadMarker::new().expect("Must run on main thread");
    let _app = NSApplication::sharedApplication(mtm);

    let sz = 1024.0f64;
    let color_space: &NSColorSpaceName = unsafe { objc2_app_kit::NSCalibratedRGBColorSpace };
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            sz as isize,
            sz as isize,
            8,
            4,
            true,
            false,
            color_space,
            0,
            0,
        )
    }
    .expect("icon bitmap rep");
    rep.setSize(CGSize::new(sz, sz));

    if let Some(base_ctx) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep) {
        let cg = base_ctx.CGContext();
        let ctx = NSGraphicsContext::graphicsContextWithCGContext_flipped(&cg, true);
        ctx.saveGraphicsState();
        NSGraphicsContext::setCurrentContext(Some(&ctx));
        objc2_core_graphics::CGContext::translate_ctm(Some(&cg), 0.0, sz);
        objc2_core_graphics::CGContext::scale_ctm(Some(&cg), 1.0, -1.0);

        // macOS standard icon inset (100px margin around 824x824 squircle)
        let pad = 100.0;
        let box_sz = sz - pad * 2.0;
        let r = 186.0;
        fill_rounded_rect(pad, pad, box_sz, box_sz, r, Rgba::new(0.04, 0.04, 0.048, 1.0));
        stroke_rounded_rect(pad + 3.0, pad + 3.0, box_sz - 6.0, box_sz - 6.0, r - 2.0, 5.0, Rgba::new(1.0, 1.0, 1.0, 0.14));

        let cx = sz * 0.5;
        let cy = sz * 0.5;
        let dial_r = 310.0;
        let orange = Rgba::new(1.0, 0.624, 0.039, 1.0);
        let white = Rgba::new(0.96, 0.96, 0.98, 1.0);

        // Subtle track + bold StandBy Orange 75% timer ring
        stroke_circle(cx, cy, dial_r, 34.0, Rgba::new(1.0, 1.0, 1.0, 0.10));
        stroke_progress_arc(cx, cy, dial_r, 0.72, 34.0, orange);

        // Minimalist 12 hour markers inside the ring
        for i in 0..12 {
            let a = (i as f64 / 12.0) * TAU - FRAC_PI_2;
            let o = dial_r - 44.0;
            let inn = o - 24.0;
            draw_line(
                cx + inn * a.cos(),
                cy + inn * a.sin(),
                cx + o * a.cos(),
                cy + o * a.sin(),
                10.0,
                Rgba::new(1.0, 1.0, 1.0, 0.45),
            );
        }

        // Classic Apple 10:10 minimalist hands
        let hr_a = (10.16 / 12.0) * TAU - FRAC_PI_2;
        let mn_a = (10.0 / 60.0) * TAU - FRAC_PI_2;
        draw_line(cx, cy, cx + 145.0 * hr_a.cos(), cy + 145.0 * hr_a.sin(), 24.0, white);
        draw_line(cx, cy, cx + 212.0 * mn_a.cos(), cy + 212.0 * mn_a.sin(), 18.0, white);
        fill_circle(cx, cy, 24.0, white);
        fill_circle(cx, cy, 13.0, orange);

        ctx.restoreGraphicsState();
        NSGraphicsContext::setCurrentContext(None);
    }

    let props: Retained<NSDictionary<objc2_app_kit::NSBitmapImageRepPropertyKey, AnyObject>> =
        NSDictionary::new();
    if let Some(png) = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &props) } {
        let bytes = unsafe { png.as_bytes_unchecked() };
        let _ = std::fs::write(out_path, bytes);
    }
}
