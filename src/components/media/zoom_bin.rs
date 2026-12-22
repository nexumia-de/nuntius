//! Nuntius: a bin that lets the user zoom and pan an image.
//!
//! Pinch (touch screen and touchpad) and Ctrl+scroll zoom, a drag pans the
//! zoomed image. Only a `GtkPicture` child is zoomed; other children (video,
//! map) are left alone.

use adw::{prelude::*, subclass::prelude::*};
use gtk::{gdk, glib, glib::clone, graphene, gsk};

use crate::prelude::*;

/// The largest zoom factor.
const MAX_SCALE: f64 = 8.0;
/// The zoom factor of one Ctrl+scroll step.
const SCROLL_STEP: f64 = 1.15;

mod imp {
    use std::cell::Cell;

    use super::*;

    /// The zoom factor, offset and focal point when a pinch began.
    type PinchStart = (f64, (f64, f64), (f64, f64));

    #[derive(Debug, glib::Properties)]
    #[properties(wrapper_type = super::ZoomBin)]
    pub struct ZoomBin {
        /// Whether the child is zoomed in.
        #[property(get)]
        zoomed: Cell<bool>,
        /// The current zoom factor.
        scale: Cell<f64>,
        /// The offset of the child's center from the bin's center.
        offset: Cell<(f64, f64)>,
        /// The zoom factor, offset and focal point when a pinch began.
        pinch_start: Cell<PinchStart>,
        /// Whether a pinch is running.
        pinching: Cell<bool>,
        /// Whether the running drag pans the child.
        panning: Cell<bool>,
        /// The offset when a drag began, or `None` to take it again.
        drag_start: Cell<Option<(f64, f64)>>,
        /// The pointer position over the bin, for Ctrl+scroll.
        pointer: Cell<Option<(f64, f64)>>,
    }

    impl Default for ZoomBin {
        fn default() -> Self {
            Self {
                zoomed: Default::default(),
                scale: Cell::new(1.0),
                offset: Default::default(),
                pinch_start: Cell::new((1.0, (0.0, 0.0), (0.0, 0.0))),
                pinching: Default::default(),
                panning: Default::default(),
                drag_start: Default::default(),
                pointer: Default::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ZoomBin {
        const NAME: &'static str = "ZoomBin";
        type Type = super::ZoomBin;
        type ParentType = adw::Bin;
    }

    #[glib::derived_properties]
    impl ObjectImpl for ZoomBin {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();

            // `AdwBin`'s layout manager would allocate the child itself and
            // GTK would never call `size_allocate()` below.
            obj.set_layout_manager(None::<gtk::LayoutManager>);
            // Keep the zoomed child inside the bin, off the header bar.
            obj.set_overflow(gtk::Overflow::Hidden);

            self.setup_pinch_and_drag();
            self.setup_pointer();
        }
    }

    impl WidgetImpl for ZoomBin {
        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            if let Some(child) = self.obj().child() {
                return child.measure(orientation, for_size);
            }

            (0, 0, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let Some(child) = self.obj().child() else {
                return;
            };

            let scale = self.scale.get();
            let allocate = |(x, y): (f64, f64)| {
                let (half_width, half_height) = (width as f32 / 2.0, height as f32 / 2.0);
                let transform = gsk::Transform::new()
                    .translate(&graphene::Point::new(
                        half_width + x as f32,
                        half_height + y as f32,
                    ))
                    .scale(scale as f32, scale as f32)
                    .translate(&graphene::Point::new(-half_width, -half_height));
                child.allocate(width, height, baseline, Some(transform));
            };

            let offset = self.offset.get();
            allocate(offset);

            // Keep the child on screen when the bin's size changes, e.g. when
            // the phone is turned.
            let clamped = clamp_offset(
                scale,
                offset,
                (f64::from(child.width()), f64::from(child.height())),
                (f64::from(width), f64::from(height)),
            );
            if clamped != offset {
                self.offset.set(clamped);
                allocate(clamped);
            }
        }
    }

    impl BinImpl for ZoomBin {}

    impl ZoomBin {
        /// Zoom with a pinch and pan with a drag.
        fn setup_pinch_and_drag(&self) {
            let obj = self.obj();

            let pinch = gtk::GestureZoom::new();
            pinch.connect_begin(clone!(
                #[weak(rename_to = imp)]
                self,
                move |gesture, _| {
                    if !imp.has_picture() {
                        gesture.set_state(gtk::EventSequenceState::Denied);
                        return;
                    }
                    let focal = gesture.bounding_box_center().unwrap_or_default();
                    imp.pinch_start
                        .set((imp.scale.get(), imp.offset.get(), focal));
                    imp.pinching.set(true);
                }
            ));
            pinch.connect_scale_changed(clone!(
                #[weak(rename_to = imp)]
                self,
                move |gesture, factor| {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    let Some(focal) = gesture.bounding_box_center() else {
                        return;
                    };
                    let (scale, offset, start_focal) = imp.pinch_start.get();
                    imp.zoom(scale * factor, scale, offset, start_focal, focal);
                }
            ));
            pinch.connect_end(clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, _| {
                    imp.pinching.set(false);
                    // A finger that stays down goes on panning from here.
                    imp.drag_start.set(None);
                }
            ));
            obj.add_controller(pinch.clone());

            let drag = gtk::GestureDrag::new();
            drag.connect_drag_begin(clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, _, _| {
                    imp.panning.set(false);
                    imp.drag_start.set(None);
                }
            ));
            drag.connect_drag_update(clone!(
                #[weak(rename_to = imp)]
                self,
                move |gesture, dx, dy| {
                    if !imp.zoomed.get() || imp.pinching.get() {
                        return;
                    }
                    if !imp.panning.get() {
                        // Leave a tap or long press (context menu) alone.
                        let threshold = f64::from(imp.obj().settings().gtk_dnd_drag_threshold());
                        if dx.hypot(dy) < threshold {
                            return;
                        }
                        gesture.set_state(gtk::EventSequenceState::Claimed);
                        imp.panning.set(true);
                    }
                    let (x, y) = imp.drag_start.get().unwrap_or_else(|| {
                        let (x, y) = imp.offset.get();
                        let start = (x - dx, y - dy);
                        imp.drag_start.set(Some(start));
                        start
                    });
                    imp.set_view(imp.scale.get(), (x + dx, y + dy));
                }
            ));
            obj.add_controller(drag.clone());
            // Grouped with the pinch, so both see the same fingers; GTK only
            // groups gestures of the same widget. The drag never denies a
            // finger: the pinch needs it while not zoomed.
            drag.group_with(&pinch);
        }

        /// Zoom with Ctrl+scroll around the pointer.
        fn setup_pointer(&self) {
            let obj = self.obj();

            let motion = gtk::EventControllerMotion::new();
            motion.connect_enter(clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, x, y| imp.pointer.set(Some((x, y)))
            ));
            motion.connect_motion(clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, x, y| imp.pointer.set(Some((x, y)))
            ));
            motion.connect_leave(clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.pointer.set(None)
            ));
            obj.add_controller(motion);

            let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
            scroll.connect_scroll(clone!(
                #[weak(rename_to = imp)]
                self,
                #[upgrade_or]
                glib::Propagation::Proceed,
                move |controller, _, dy| {
                    if !controller
                        .current_event_state()
                        .contains(gdk::ModifierType::CONTROL_MASK)
                        || !imp.has_picture()
                    {
                        return glib::Propagation::Proceed;
                    }
                    let scale = imp.scale.get();
                    let offset = imp.offset.get();
                    let obj = imp.obj();
                    let pointer = imp
                        .pointer
                        .get()
                        .unwrap_or((f64::from(obj.width()) / 2.0, f64::from(obj.height()) / 2.0));
                    imp.zoom(
                        scale * SCROLL_STEP.powf(-dy),
                        scale,
                        offset,
                        pointer,
                        pointer,
                    );
                    glib::Propagation::Stop
                }
            ));
            obj.add_controller(scroll);
        }

        /// Whether the child is an image that can be zoomed.
        fn has_picture(&self) -> bool {
            self.obj()
                .child()
                .is_some_and(|child| child.is::<gtk::Picture>())
        }

        /// Zoom from the given zoom factor and offset to the given zoom
        /// factor, so the point of the child that was under `start_focal`
        /// ends up under `focal`.
        fn zoom(
            &self,
            scale: f64,
            start_scale: f64,
            start_offset: (f64, f64),
            start_focal: (f64, f64),
            focal: (f64, f64),
        ) {
            let scale = scale.clamp(1.0, MAX_SCALE);
            let obj = self.obj();
            let (center_x, center_y) =
                (f64::from(obj.width()) / 2.0, f64::from(obj.height()) / 2.0);
            let ratio = scale / start_scale;
            let x = focal.0 - center_x - ratio * (start_focal.0 - center_x - start_offset.0);
            let y = focal.1 - center_y - ratio * (start_focal.1 - center_y - start_offset.1);

            self.set_view(scale, (x, y));
        }

        /// Set the zoom factor and the offset, keeping the child on screen.
        pub(super) fn set_view(&self, scale: f64, (x, y): (f64, f64)) {
            let obj = self.obj();
            let (scale, offset) = if scale <= 1.001 {
                (1.0, (0.0, 0.0))
            } else {
                let child_size = obj
                    .child()
                    .map(|child| (f64::from(child.width()), f64::from(child.height())))
                    .unwrap_or_default();
                let size = (f64::from(obj.width()), f64::from(obj.height()));
                (scale, clamp_offset(scale, (x, y), child_size, size))
            };

            self.scale.set(scale);
            self.offset.set(offset);

            let zoomed = scale > 1.0;
            if self.zoomed.get() != zoomed {
                self.zoomed.set(zoomed);
                obj.notify_zoomed();
            }

            obj.queue_allocate();
        }
    }
}

/// Clamp the offset so the child, zoomed by `scale`, covers as much of the
/// bin as it can.
fn clamp_offset(
    scale: f64,
    (x, y): (f64, f64),
    (child_width, child_height): (f64, f64),
    (width, height): (f64, f64),
) -> (f64, f64) {
    let max_x = ((scale * child_width - width) / 2.0).max(0.0);
    let max_y = ((scale * child_height - height) / 2.0).max(0.0);
    (x.clamp(-max_x, max_x), y.clamp(-max_y, max_y))
}

glib::wrapper! {
    /// A bin that lets the user zoom and pan an image.
    pub struct ZoomBin(ObjectSubclass<imp::ZoomBin>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl IsABin for ZoomBin {}

impl ZoomBin {
    /// Show the whole child again.
    pub(crate) fn reset_zoom(&self) {
        self.imp().set_view(1.0, (0.0, 0.0));
    }
}
