//! imfram: the egui UI layer wobble and graav share. Blender muscle memory on
//! every canvas, one set of controls, one window shell.
//!
//! | module        | from   | what it owns                                                  |
//! |---------------|--------|---------------------------------------------------------------|
//! | `shell`       | graav  | a GPU handle, an egui layer painted into any view, an OS window of egui |
//! | `dock`        | graav  | panels as dock tabs across tool windows; drag a tab out to detach it |
//! | `tiltmenu`    | wobble | the menubar's swung dropdowns                                 |
//! | `hudkeys`     | wobble | hotkey caps fanned along a view's top                         |
//! | `piemenu`     | graav  | a ring of items round a point, picked by the way the hand points |
//! | `nav`         | both   | Blender-style pan / zoom classifiers for any 2D canvas        |
//! | `view3d`      | wobble | a 3D view's orbiting eye: Blender's hands, numpad views, grid, gizmo |
//! | `widgets`     | graav  | sliders with drag rates, folding groups, row tooltips, key strips |
//! | `canvas`      | new    | a canvas for vector, pictures, video and notes: Blender hands, G/R/S, a stack |
//! | `nodeview`    | graav  | a node canvas for any graph: wires, magnet, splice, dots, stretch, search, tidy |
//! | `numfield`    | wobble | a DragValue in a fixed box, decimals dropping to fit          |
//! | `rgbslider`   | wobble | the RGB triple slider                                         |
//! | `colorpicker` | wobble | swatch + popup picker (wheel, rgb, hsl, Oklch), hex, eyedropper hook |
//! | `eyedrop`     | wobble | hover a colour control, press E, sample a texture             |
//! | `textedit`    | new    | a line, a paragraph, or code: gutter, tabs, a small lexer       |
//! | `history`     | graav  | snapshot undo that settles an edit burst into one step        |
//! | `props`       | new    | the properties sheet: aligned rows, reset dots, key dots      |
//! | `composer`    | new    | a panel filled at run time with controls dragged from anywhere |
//! | `outliner`    | new    | a tree view: select, rename, drag to reorder or reparent      |
//! | `table`       | new    | a table: sortable, resizable columns, virtual rows            |
//! | `palette`     | new    | a command palette: fuzzy search over actions, recent first    |
//! | `dialog`      | new    | modal confirm, prompt, progress; a settings-window frame      |
//! | `toast`       | new    | transient notices stacked in a corner                         |
//! | `statusbar`   | new    | a bottom strip: keyed segments, a flash, a progress bar       |
//! | `timeline`    | new    | a timeline: range, playhead, keys, scrub, transport           |
//! | `imageview`   | new    | an image at zoom and pan with a pixel readout                 |
//! | `theme`       | wobble | the slot engine: `slots!`, links, hex overrides, the colours window |
//! | `keymap`      | wobble | bindings, overrides, conflicts, the rebind keyboard window    |
//! | `filebrowser` | new    | an in-app file browser: places, crumbs, filter, pick (native)  |
//! | `fonts`       | new    | font size and a user's font file, applied to a context         |
//! | `filedialog`  | wobble | rfd on native, a stand-in on the web                          |
//! | `bg`          | wobble | fire-and-forget work: a thread, or inline on the web          |
//! | `snapshot`    | wobble | test: CPU-rasterized egui output for geometry asserts         |
//! | `uishot`      | wobble | test: the real renderer to a PNG, to look at                  |
//!
//! Everything here depends on egui (and wgpu / winit for the shell) only:
//! an app hands in its own state through closures and traits. Theme slots
//! and key maps stay in the apps for now; see the README.

pub mod bg;
pub mod canvas;
pub mod gallery;
pub mod dialog;
pub mod imageview;
pub mod keymap;
pub mod outliner;
pub mod palette;
pub mod props;
pub mod statusbar;
pub mod table;
pub mod theme;
pub mod timeline;
pub mod toast;
pub mod colorpicker;
pub mod composer;
pub mod eyedrop;
pub mod filedialog;
pub mod fonts;
pub mod history;
pub mod hudkeys;
pub mod nav;
pub mod nodeview;
pub mod piemenu;
pub mod numfield;
pub mod rgbslider;
pub mod snapshot;
pub mod textedit;
pub mod tiltmenu;
pub mod view3d;
pub mod widgets;

pub mod dock;
#[cfg(not(target_arch = "wasm32"))]
pub mod filebrowser;
pub mod shell;
#[cfg(not(target_arch = "wasm32"))]
pub mod uishot;

#[cfg(not(target_arch = "wasm32"))]
pub use shell::{EguiLayer, Gpu, UiApp, UiWindow};
#[cfg(target_arch = "wasm32")]
pub use shell::UiApp;
