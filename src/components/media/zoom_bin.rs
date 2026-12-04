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
        pinch_start: Cell<(f64, (f64, f64), (f64, f64))>,
        /// Whether a pinch is running.
        pinching: Cell<bool>,
        /// The offset when a drag began, or `None` to take it again.
        drag_start: Cell<Option<(f64, f64)>>,
        /// The last pointer position, for Ctrl+scroll.
        pointer: Cell<(f64, f64)>,
    }

    impl Default for ZoomBin {
        fn default() -> Self {
            Self {
                zoomed: Default::default(),
                scale: Cell::new(1.0),
                offset: Default::default(),
                pinch_start: Cell::new((1.0, (0.0, 0.0), (0.0, 0.0))),
                pinching: Default::default(),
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
            obj.add_controller(pinch);

            let drag = gtk::GestureDrag::new();
            drag.connect_drag_begin(clone!(
                #[weak(rename_to = imp)]
                self,
                move |gesture, _, _| {
                    if !imp.zoomed.get() {
                        gesture.set_state(gtk::EventSequenceState::Denied);
                        return;
                    }
                    imp.drag_start.set(Some(imp.offset.get()));
                }
            ));
            drag.connect_drag_update(clone!(
                #[weak(rename_to = imp)]
                self,
                move |gesture, dx, dy| {
                    if !imp.zoomed.get() || imp.pinching.get() {
                        return;
                    }
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    let (x, y) = match imp.drag_start.get() {
                        Some(start) => start,
                        None => {
                            let (x, y) = imp.offset.get();
                            let start = (x - dx, y - dy);
                            imp.drag_start.set(Some(start));
                            start
                        }
                    };
                    imp.set_view(imp.scale.get(), (x + dx, y + dy));
                }
            ));
            obj.add_controller(drag);

            let motion = gtk::EventControllerMotion::new();
            motion.connect_motion(clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, x, y| imp.pointer.set((x, y))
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
                    let pointer = imp.pointer.get();
                    imp.zoom(scale * SCROLL_STEP.powf(-dy), scale, offset, pointer, pointer);
                    glib::Propagation::Stop
                }
            ));
            obj.add_controller(scroll);
        }
    }

    impl WidgetImpl for ZoomBin {
        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let Some(child) = self.obj().child() else {
                return;
            };

            let scale = self.scale.get() as f32;
            let (x, y) = self.offset.get();
            let (half_width, half_height) = (width as f32 / 2.0, height as f32 / 2.0);
            let transform = gsk::Transform::new()
                .translate(&graphene::Point::new(
                    half_width + x as f32,
                    half_height + y as f32,
                ))
                .scale(scale, scale)
                .translate(&graphene::Point::new(-half_width, -half_height));

            child.allocate(width, height, baseline, Some(transform));
        }
    }

    impl BinImpl for ZoomBin {}

    impl ZoomBin {
        /// Whether the child is an image that can be zoomed.
        fn has_picture(&self) -> bool {
            self.obj().child().is_some_and(|child| child.is::<gtk::Picture>())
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
            let (center_x, center_y) = (
                f64::from(obj.width()) / 2.0,
                f64::from(obj.height()) / 2.0,
            );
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
                let (child_width, child_height) = obj
                    .child()
                    .map(|child| (f64::from(child.width()), f64::from(child.height())))
                    .unwrap_or_default();
                let max_x = ((scale * child_width - f64::from(obj.width())) / 2.0).max(0.0);
                let max_y = ((scale * child_height - f64::from(obj.height())) / 2.0).max(0.0);
                (scale, (x.clamp(-max_x, max_x), y.clamp(-max_y, max_y)))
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
