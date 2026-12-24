//! Dynamic FFI bindings to `libpdfium.so` (`NAKAR_PDFIUM`).
//! PDFium is not thread-safe: this structure lives and is used only on the thread owning the document.
use super::*;
use std::{
    collections::HashMap,
    ffi::{CString, c_char, c_double, c_float, c_int, c_uint, c_ulong, c_ushort, c_void},
    fs::File,
    io::Write,
    os::fd::AsRawFd,
    ptr,
    sync::OnceLock,
};

pub(crate) type Doc = *mut c_void;
pub(crate) type Page = *mut c_void;
pub(crate) type Bitmap = *mut c_void;
pub(crate) type TextPage = *mut c_void;
pub(crate) type Link = *mut c_void;
pub(crate) type Dest = *mut c_void;
pub(crate) type Action = *mut c_void;
pub(crate) type Bookmark = *mut c_void;
pub(crate) type Annot = *mut c_void;
pub(crate) type FormHandle = *mut c_void;
pub(crate) type PageObj = *mut c_void;
pub(crate) type Font = *mut c_void;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct FsSizeF {
    pub width: c_float,
    pub height: c_float,
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub(crate) struct FsRectF {
    pub left: c_float,
    pub top: c_float,
    pub right: c_float,
    pub bottom: c_float,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct FsPointF {
    pub x: c_float,
    pub y: c_float,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct FsQuadPointsF {
    pub x1: c_float,
    pub y1: c_float,
    pub x2: c_float,
    pub y2: c_float,
    pub x3: c_float,
    pub y3: c_float,
    pub x4: c_float,
    pub y4: c_float,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct FsMatrix {
    pub a: c_float,
    pub b: c_float,
    pub c: c_float,
    pub d: c_float,
    pub e: c_float,
    pub f: c_float,
}

#[repr(C)]
pub(crate) struct FpdfFormFillInfo {
    pub version: c_int,
    pub _pad: [*mut c_void; 40],
}

impl Default for FpdfFormFillInfo {
    fn default() -> Self {
        Self {
            version: 2,
            _pad: [ptr::null_mut(); 40],
        }
    }
}

#[repr(C)]
pub(crate) struct FpdfFileWrite {
    pub version: c_int,
    pub write_block: unsafe extern "C" fn(*mut FpdfFileWrite, *const c_void, c_ulong) -> c_int,
}

#[repr(C)]
struct VecFileWrite {
    base: FpdfFileWrite,
    out: Vec<u8>,
}

unsafe extern "C" fn write_block_vec(
    p_this: *mut FpdfFileWrite,
    p_data: *const c_void,
    size: c_ulong,
) -> c_int {
    let w = unsafe { &mut *(p_this.cast::<VecFileWrite>()) };
    if !p_data.is_null() && size > 0 {
        let slice = unsafe { std::slice::from_raw_parts(p_data.cast::<u8>(), size as usize) };
        w.out.extend_from_slice(slice);
    }
    1
}

#[repr(C)]
pub(crate) struct FpdfFileAccess {
    pub m_file_length: c_ulong,
    pub m_get_block: unsafe extern "C" fn(*mut c_void, c_ulong, *mut u8, c_ulong) -> c_int,
    pub m_param: *mut c_void,
}

unsafe extern "C" fn get_block_slice(
    param: *mut c_void,
    position: c_ulong,
    p_buf: *mut u8,
    size: c_ulong,
) -> c_int {
    let slice = unsafe { &*(param.cast::<&[u8]>()) };
    let pos = position as usize;
    let len = size as usize;
    if pos.saturating_add(len) > slice.len() {
        return 0;
    }
    unsafe { ptr::copy_nonoverlapping(slice.as_ptr().add(pos), p_buf, len) };
    1
}

pub(crate) const FPDF_ANNOT: c_int = 0x01;
pub(crate) const FPDF_FONT_TRUETYPE: c_int = 2;
pub(crate) const FPDF_BITMAP_BGRA: c_int = 4;
const PDFACTION_GOTO: c_ulong = 1;
const PDFACTION_URI: c_ulong = 3;

macro_rules! sym {
    ($h:expr, $name:literal, $ty:ty) => {{
        let p = libc::dlsym($h, concat!($name, "\0").as_ptr().cast());
        if p.is_null() {
            bail!(failure(
                "format",
                concat!("Missing symbol in libpdfium: ", $name)
            ));
        }
        std::mem::transmute::<*mut c_void, $ty>(p)
    }};
}

pub struct PdfiumApi {
    handle: *mut c_void,
    pub(crate) init: unsafe extern "C" fn(),
    pub(crate) destroy: unsafe extern "C" fn(),
    pub(crate) load_doc: unsafe extern "C" fn(*const c_char, *const c_char) -> Doc,
    pub(crate) load_mem_doc: unsafe extern "C" fn(*const c_void, c_int, *const c_char) -> Doc,
    pub(crate) create_doc: unsafe extern "C" fn() -> Doc,
    pub(crate) close_doc: unsafe extern "C" fn(Doc),
    pub(crate) last_error: unsafe extern "C" fn() -> c_ulong,
    pub(crate) page_count: unsafe extern "C" fn(Doc) -> c_int,
    pub(crate) page_size_f: unsafe extern "C" fn(Doc, c_int, *mut FsSizeF) -> c_int,
    pub(crate) meta_text: unsafe extern "C" fn(Doc, *const c_char, *mut c_void, c_ulong) -> c_ulong,
    pub(crate) file_version: unsafe extern "C" fn(Doc, *mut c_int) -> c_int,
    pub(crate) doc_perms: unsafe extern "C" fn(Doc) -> c_ulong,
    pub(crate) sec_rev: unsafe extern "C" fn(Doc) -> c_int,
    pub(crate) form_type: unsafe extern "C" fn(Doc) -> c_int,
    pub(crate) sig_count: unsafe extern "C" fn(Doc) -> c_int,
    pub(crate) load_page: unsafe extern "C" fn(Doc, c_int) -> Page,
    pub(crate) close_page: unsafe extern "C" fn(Page),
    pub(crate) page_new: unsafe extern "C" fn(Doc, c_int, c_double, c_double) -> Page,
    pub(crate) page_delete: unsafe extern "C" fn(Doc, c_int),
    pub(crate) page_get_rot: unsafe extern "C" fn(Page) -> c_int,
    pub(crate) page_set_rot: unsafe extern "C" fn(Page, c_int),
    pub(crate) page_flatten: unsafe extern "C" fn(Page, c_int) -> c_int,
    pub(crate) page_gen_content: unsafe extern "C" fn(Page) -> c_int,
    pub(crate) import_pages_by_index:
        unsafe extern "C" fn(Doc, Doc, *const c_int, c_ulong, c_int) -> c_int,
    pub(crate) move_pages: unsafe extern "C" fn(Doc, *const c_int, c_ulong, c_int) -> c_int,
    pub(crate) save_as_copy: unsafe extern "C" fn(Doc, *mut FpdfFileWrite, c_ulong) -> c_int,
    pub(crate) page_width_f: unsafe extern "C" fn(Page) -> c_float,
    pub(crate) page_height_f: unsafe extern "C" fn(Page) -> c_float,
    pub(crate) bmp_create: unsafe extern "C" fn(c_int, c_int, c_int) -> Bitmap,
    pub(crate) bmp_create_ex:
        unsafe extern "C" fn(c_int, c_int, c_int, *mut c_void, c_int) -> Bitmap,
    pub(crate) bmp_fill: unsafe extern "C" fn(Bitmap, c_int, c_int, c_int, c_int, c_uint),
    pub(crate) bmp_buf: unsafe extern "C" fn(Bitmap) -> *mut u8,
    pub(crate) bmp_stride: unsafe extern "C" fn(Bitmap) -> c_int,
    pub(crate) bmp_width: unsafe extern "C" fn(Bitmap) -> c_int,
    pub(crate) bmp_height: unsafe extern "C" fn(Bitmap) -> c_int,
    pub(crate) bmp_format: unsafe extern "C" fn(Bitmap) -> c_int,
    pub(crate) bmp_destroy: unsafe extern "C" fn(Bitmap),
    pub(crate) render_bmp:
        unsafe extern "C" fn(Bitmap, Page, c_int, c_int, c_int, c_int, c_int, c_int),
    pub(crate) render_bmp_mat:
        unsafe extern "C" fn(Bitmap, Page, *const FsMatrix, *const FsRectF, c_int),
    pub(crate) ffl_draw:
        unsafe extern "C" fn(FormHandle, Bitmap, Page, c_int, c_int, c_int, c_int, c_int, c_int),
    pub(crate) page_to_dev: unsafe extern "C" fn(
        Page,
        c_int,
        c_int,
        c_int,
        c_int,
        c_int,
        c_double,
        c_double,
        *mut c_int,
        *mut c_int,
    ) -> c_int,
    pub(crate) dev_to_page: unsafe extern "C" fn(
        Page,
        c_int,
        c_int,
        c_int,
        c_int,
        c_int,
        c_int,
        c_int,
        *mut c_double,
        *mut c_double,
    ) -> c_int,
    pub(crate) text_load: unsafe extern "C" fn(Page) -> TextPage,
    pub(crate) text_close: unsafe extern "C" fn(TextPage),
    pub(crate) text_count: unsafe extern "C" fn(TextPage) -> c_int,
    pub(crate) text_get: unsafe extern "C" fn(TextPage, c_int, c_int, *mut c_ushort) -> c_int,
    pub(crate) text_box: unsafe extern "C" fn(
        TextPage,
        c_int,
        *mut c_double,
        *mut c_double,
        *mut c_double,
        *mut c_double,
    ) -> c_int,
    pub(crate) link_enum: unsafe extern "C" fn(Page, *mut c_int, *mut Link) -> c_int,
    pub(crate) link_rect: unsafe extern "C" fn(Link, *mut FsRectF) -> c_int,
    pub(crate) link_dest: unsafe extern "C" fn(Doc, Link) -> Dest,
    pub(crate) link_action: unsafe extern "C" fn(Link) -> Action,
    pub(crate) action_type: unsafe extern "C" fn(Action) -> c_ulong,
    pub(crate) action_dest: unsafe extern "C" fn(Doc, Action) -> Dest,
    pub(crate) action_uri: unsafe extern "C" fn(Doc, Action, *mut c_void, c_ulong) -> c_ulong,
    pub(crate) dest_page: unsafe extern "C" fn(Doc, Dest) -> c_int,
    pub(crate) dest_loc: unsafe extern "C" fn(
        Dest,
        *mut c_int,
        *mut c_int,
        *mut c_int,
        *mut c_float,
        *mut c_float,
        *mut c_float,
    ) -> c_int,
    pub(crate) bm_first: unsafe extern "C" fn(Doc, Bookmark) -> Bookmark,
    pub(crate) bm_next: unsafe extern "C" fn(Doc, Bookmark) -> Bookmark,
    pub(crate) bm_title: unsafe extern "C" fn(Bookmark, *mut c_void, c_ulong) -> c_ulong,
    pub(crate) bm_dest: unsafe extern "C" fn(Doc, Bookmark) -> Dest,
    pub(crate) bm_action: unsafe extern "C" fn(Bookmark) -> Action,
    // Formularios
    pub(crate) form_init: unsafe extern "C" fn(Doc, *mut FpdfFormFillInfo) -> FormHandle,
    pub(crate) form_exit: unsafe extern "C" fn(FormHandle),
    pub(crate) form_after_load: unsafe extern "C" fn(Page, FormHandle),
    pub(crate) form_before_close: unsafe extern "C" fn(Page, FormHandle),
    pub(crate) form_focus_annot: unsafe extern "C" fn(FormHandle, Annot) -> c_int,
    pub(crate) form_kill_focus: unsafe extern "C" fn(FormHandle) -> c_int,
    pub(crate) form_select_all: unsafe extern "C" fn(FormHandle, Page) -> c_int,
    pub(crate) form_replace_sel: unsafe extern "C" fn(FormHandle, Page, *const c_ushort),
    pub(crate) form_on_char: unsafe extern "C" fn(FormHandle, Page, c_int, c_int) -> c_int,
    pub(crate) form_set_idx_sel: unsafe extern "C" fn(FormHandle, Page, c_int, c_int) -> c_int,
    // Anotaciones
    pub(crate) annot_count: unsafe extern "C" fn(Page) -> c_int,
    pub(crate) annot_get: unsafe extern "C" fn(Page, c_int) -> Annot,
    pub(crate) annot_close: unsafe extern "C" fn(Annot),
    pub(crate) annot_create: unsafe extern "C" fn(Page, c_int) -> Annot,
    pub(crate) annot_remove: unsafe extern "C" fn(Page, c_int) -> c_int,
    pub(crate) annot_subtype: unsafe extern "C" fn(Annot) -> c_int,
    pub(crate) annot_get_rect: unsafe extern "C" fn(Annot, *mut FsRectF) -> c_int,
    pub(crate) annot_set_rect: unsafe extern "C" fn(Annot, *const FsRectF) -> c_int,
    pub(crate) annot_get_color: unsafe extern "C" fn(
        Annot,
        c_int,
        *mut c_uint,
        *mut c_uint,
        *mut c_uint,
        *mut c_uint,
    ) -> c_int,
    pub(crate) annot_set_color:
        unsafe extern "C" fn(Annot, c_int, c_uint, c_uint, c_uint, c_uint) -> c_int,
    pub(crate) annot_get_str:
        unsafe extern "C" fn(Annot, *const c_char, *mut c_ushort, c_ulong) -> c_ulong,
    pub(crate) annot_set_str: unsafe extern "C" fn(Annot, *const c_char, *const c_ushort) -> c_int,
    pub(crate) annot_get_num: unsafe extern "C" fn(Annot, *const c_char, *mut c_float) -> c_int,
    pub(crate) annot_set_flags: unsafe extern "C" fn(Annot, c_int) -> c_int,
    pub(crate) annot_set_border: unsafe extern "C" fn(Annot, c_float, c_float, c_float) -> c_int,
    pub(crate) annot_count_quads: unsafe extern "C" fn(Annot) -> usize,
    pub(crate) annot_get_quad: unsafe extern "C" fn(Annot, usize, *mut FsQuadPointsF) -> c_int,
    pub(crate) annot_append_quad: unsafe extern "C" fn(Annot, *const FsQuadPointsF) -> c_int,
    pub(crate) annot_set_quad: unsafe extern "C" fn(Annot, usize, *const FsQuadPointsF) -> c_int,
    pub(crate) annot_ink_count: unsafe extern "C" fn(Annot) -> c_ulong,
    pub(crate) annot_ink_path: unsafe extern "C" fn(Annot, c_ulong, *mut FsPointF, usize) -> usize,
    pub(crate) annot_ink_add: unsafe extern "C" fn(Annot, *const FsPointF, usize) -> c_int,
    pub(crate) annot_ink_clear: unsafe extern "C" fn(Annot) -> c_int,
    pub(crate) annot_append_obj: unsafe extern "C" fn(Annot, PageObj) -> c_int,
    pub(crate) annot_obj_count: unsafe extern "C" fn(Annot) -> c_int,
    pub(crate) annot_obj_get: unsafe extern "C" fn(Annot, c_int) -> PageObj,
    pub(crate) annot_obj_update: unsafe extern "C" fn(Annot, PageObj) -> c_int,
    pub(crate) annot_field_type: unsafe extern "C" fn(FormHandle, Annot) -> c_int,
    pub(crate) annot_field_flags: unsafe extern "C" fn(FormHandle, Annot) -> c_int,
    pub(crate) annot_field_name:
        unsafe extern "C" fn(FormHandle, Annot, *mut c_ushort, c_ulong) -> c_ulong,
    pub(crate) annot_field_alt:
        unsafe extern "C" fn(FormHandle, Annot, *mut c_ushort, c_ulong) -> c_ulong,
    pub(crate) annot_field_val:
        unsafe extern "C" fn(FormHandle, Annot, *mut c_ushort, c_ulong) -> c_ulong,
    pub(crate) annot_is_checked: unsafe extern "C" fn(FormHandle, Annot) -> c_int,
    pub(crate) annot_opt_count: unsafe extern "C" fn(FormHandle, Annot) -> c_int,
    pub(crate) annot_opt_label:
        unsafe extern "C" fn(FormHandle, Annot, c_int, *mut c_ushort, c_ulong) -> c_ulong,
    // Page objects and fonts
    pub(crate) font_load: unsafe extern "C" fn(Doc, *const u8, u32, c_int, c_int) -> Font,
    pub(crate) obj_create_text: unsafe extern "C" fn(Doc, Font, c_float) -> PageObj,
    pub(crate) obj_set_text: unsafe extern "C" fn(PageObj, *const c_ushort) -> c_int,
    pub(crate) obj_new_image: unsafe extern "C" fn(Doc) -> PageObj,
    pub(crate) img_set_bmp: unsafe extern "C" fn(*mut Page, c_int, PageObj, Bitmap) -> c_int,
    pub(crate) img_load_jpeg_inline:
        unsafe extern "C" fn(*mut Page, c_int, PageObj, *mut FpdfFileAccess) -> c_int,
    pub(crate) img_set_mat: unsafe extern "C" fn(
        PageObj,
        c_double,
        c_double,
        c_double,
        c_double,
        c_double,
        c_double,
    ) -> c_int,
    pub(crate) img_get_bmp: unsafe extern "C" fn(PageObj) -> Bitmap,
    pub(crate) img_get_raw: unsafe extern "C" fn(PageObj, *mut c_void, c_ulong) -> c_ulong,
    pub(crate) img_pixel_size: unsafe extern "C" fn(PageObj, *mut c_uint, *mut c_uint) -> c_int,
    pub(crate) obj_new_path: unsafe extern "C" fn(c_float, c_float) -> PageObj,
    pub(crate) path_move_to: unsafe extern "C" fn(PageObj, c_float, c_float) -> c_int,
    pub(crate) path_line_to: unsafe extern "C" fn(PageObj, c_float, c_float) -> c_int,
    pub(crate) path_bezier_to: unsafe extern "C" fn(
        PageObj,
        c_float,
        c_float,
        c_float,
        c_float,
        c_float,
        c_float,
    ) -> c_int,
    pub(crate) path_close: unsafe extern "C" fn(PageObj) -> c_int,
    pub(crate) path_draw_mode: unsafe extern "C" fn(PageObj, c_int, c_int) -> c_int,
    pub(crate) obj_set_fill: unsafe extern "C" fn(PageObj, c_uint, c_uint, c_uint, c_uint) -> c_int,
    pub(crate) obj_get_fill:
        unsafe extern "C" fn(PageObj, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int,
    pub(crate) obj_set_stroke:
        unsafe extern "C" fn(PageObj, c_uint, c_uint, c_uint, c_uint) -> c_int,
    pub(crate) obj_get_stroke:
        unsafe extern "C" fn(PageObj, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int,
    pub(crate) obj_set_stroke_w: unsafe extern "C" fn(PageObj, c_float) -> c_int,
    pub(crate) obj_transform:
        unsafe extern "C" fn(PageObj, c_double, c_double, c_double, c_double, c_double, c_double),
    pub(crate) obj_bounds: unsafe extern "C" fn(
        PageObj,
        *mut c_float,
        *mut c_float,
        *mut c_float,
        *mut c_float,
    ) -> c_int,
    pub(crate) obj_type: unsafe extern "C" fn(PageObj) -> c_int,
    pub(crate) page_insert_obj: unsafe extern "C" fn(Page, PageObj),
    pub(crate) page_count_objs: unsafe extern "C" fn(Page) -> c_int,
    pub(crate) page_get_obj: unsafe extern "C" fn(Page, c_int) -> PageObj,
}

impl Drop for PdfiumApi {
    fn drop(&mut self) {
        unsafe {
            (self.destroy)();
            if !self.handle.is_null() {
                libc::dlclose(self.handle);
            }
        }
    }
}

impl PdfiumApi {
    pub fn load() -> Result<Self> {
        let mut cands = Vec::new();
        if let Ok(p) = env::var("NAKAR_PDFIUM")
            && !p.is_empty()
        {
            cands.push(p);
        }
        if let Some(p) = option_env!("NAKAR_PDFIUM")
            && !p.is_empty()
        {
            cands.push(p.to_string());
        }
        cands.push("libpdfium.so".to_string());

        let mut handle = ptr::null_mut();
        for c in &cands {
            if let Ok(cs) = CString::new(c.as_str()) {
                handle = unsafe { libc::dlopen(cs.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
                if !handle.is_null() {
                    break;
                }
            }
        }
        if handle.is_null() {
            bail!(failure(
                "format",
                nakar_language::t("libpdfium.so library not found")
            ));
        }

        unsafe {
            let api = Self {
                handle,
                init: sym!(handle, "FPDF_InitLibrary", unsafe extern "C" fn()),
                destroy: sym!(handle, "FPDF_DestroyLibrary", unsafe extern "C" fn()),
                load_doc: sym!(
                    handle,
                    "FPDF_LoadDocument",
                    unsafe extern "C" fn(*const c_char, *const c_char) -> Doc
                ),
                load_mem_doc: sym!(
                    handle,
                    "FPDF_LoadMemDocument",
                    unsafe extern "C" fn(*const c_void, c_int, *const c_char) -> Doc
                ),
                create_doc: sym!(
                    handle,
                    "FPDF_CreateNewDocument",
                    unsafe extern "C" fn() -> Doc
                ),
                close_doc: sym!(handle, "FPDF_CloseDocument", unsafe extern "C" fn(Doc)),
                last_error: sym!(
                    handle,
                    "FPDF_GetLastError",
                    unsafe extern "C" fn() -> c_ulong
                ),
                page_count: sym!(
                    handle,
                    "FPDF_GetPageCount",
                    unsafe extern "C" fn(Doc) -> c_int
                ),
                page_size_f: sym!(
                    handle,
                    "FPDF_GetPageSizeByIndexF",
                    unsafe extern "C" fn(Doc, c_int, *mut FsSizeF) -> c_int
                ),
                meta_text: sym!(
                    handle,
                    "FPDF_GetMetaText",
                    unsafe extern "C" fn(Doc, *const c_char, *mut c_void, c_ulong) -> c_ulong
                ),
                file_version: sym!(
                    handle,
                    "FPDF_GetFileVersion",
                    unsafe extern "C" fn(Doc, *mut c_int) -> c_int
                ),
                doc_perms: sym!(
                    handle,
                    "FPDF_GetDocPermissions",
                    unsafe extern "C" fn(Doc) -> c_ulong
                ),
                sec_rev: sym!(
                    handle,
                    "FPDF_GetSecurityHandlerRevision",
                    unsafe extern "C" fn(Doc) -> c_int
                ),
                form_type: sym!(
                    handle,
                    "FPDF_GetFormType",
                    unsafe extern "C" fn(Doc) -> c_int
                ),
                sig_count: sym!(
                    handle,
                    "FPDF_GetSignatureCount",
                    unsafe extern "C" fn(Doc) -> c_int
                ),
                load_page: sym!(
                    handle,
                    "FPDF_LoadPage",
                    unsafe extern "C" fn(Doc, c_int) -> Page
                ),
                close_page: sym!(handle, "FPDF_ClosePage", unsafe extern "C" fn(Page)),
                page_new: sym!(
                    handle,
                    "FPDFPage_New",
                    unsafe extern "C" fn(Doc, c_int, c_double, c_double) -> Page
                ),
                page_delete: sym!(handle, "FPDFPage_Delete", unsafe extern "C" fn(Doc, c_int)),
                page_get_rot: sym!(
                    handle,
                    "FPDFPage_GetRotation",
                    unsafe extern "C" fn(Page) -> c_int
                ),
                page_set_rot: sym!(
                    handle,
                    "FPDFPage_SetRotation",
                    unsafe extern "C" fn(Page, c_int)
                ),
                page_flatten: sym!(
                    handle,
                    "FPDFPage_Flatten",
                    unsafe extern "C" fn(Page, c_int) -> c_int
                ),
                page_gen_content: sym!(
                    handle,
                    "FPDFPage_GenerateContent",
                    unsafe extern "C" fn(Page) -> c_int
                ),
                import_pages_by_index: sym!(
                    handle,
                    "FPDF_ImportPagesByIndex",
                    unsafe extern "C" fn(Doc, Doc, *const c_int, c_ulong, c_int) -> c_int
                ),
                move_pages: sym!(
                    handle,
                    "FPDF_MovePages",
                    unsafe extern "C" fn(Doc, *const c_int, c_ulong, c_int) -> c_int
                ),
                save_as_copy: sym!(
                    handle,
                    "FPDF_SaveAsCopy",
                    unsafe extern "C" fn(Doc, *mut FpdfFileWrite, c_ulong) -> c_int
                ),
                page_width_f: sym!(
                    handle,
                    "FPDF_GetPageWidthF",
                    unsafe extern "C" fn(Page) -> c_float
                ),
                page_height_f: sym!(
                    handle,
                    "FPDF_GetPageHeightF",
                    unsafe extern "C" fn(Page) -> c_float
                ),
                bmp_create: sym!(
                    handle,
                    "FPDFBitmap_Create",
                    unsafe extern "C" fn(c_int, c_int, c_int) -> Bitmap
                ),
                bmp_create_ex: sym!(
                    handle,
                    "FPDFBitmap_CreateEx",
                    unsafe extern "C" fn(c_int, c_int, c_int, *mut c_void, c_int) -> Bitmap
                ),
                bmp_fill: sym!(
                    handle,
                    "FPDFBitmap_FillRect",
                    unsafe extern "C" fn(Bitmap, c_int, c_int, c_int, c_int, c_uint)
                ),
                bmp_buf: sym!(
                    handle,
                    "FPDFBitmap_GetBuffer",
                    unsafe extern "C" fn(Bitmap) -> *mut u8
                ),
                bmp_stride: sym!(
                    handle,
                    "FPDFBitmap_GetStride",
                    unsafe extern "C" fn(Bitmap) -> c_int
                ),
                bmp_width: sym!(
                    handle,
                    "FPDFBitmap_GetWidth",
                    unsafe extern "C" fn(Bitmap) -> c_int
                ),
                bmp_height: sym!(
                    handle,
                    "FPDFBitmap_GetHeight",
                    unsafe extern "C" fn(Bitmap) -> c_int
                ),
                bmp_format: sym!(
                    handle,
                    "FPDFBitmap_GetFormat",
                    unsafe extern "C" fn(Bitmap) -> c_int
                ),
                bmp_destroy: sym!(handle, "FPDFBitmap_Destroy", unsafe extern "C" fn(Bitmap)),
                render_bmp: sym!(
                    handle,
                    "FPDF_RenderPageBitmap",
                    unsafe extern "C" fn(Bitmap, Page, c_int, c_int, c_int, c_int, c_int, c_int)
                ),
                render_bmp_mat: sym!(
                    handle,
                    "FPDF_RenderPageBitmapWithMatrix",
                    unsafe extern "C" fn(Bitmap, Page, *const FsMatrix, *const FsRectF, c_int)
                ),
                ffl_draw: sym!(
                    handle,
                    "FPDF_FFLDraw",
                    unsafe extern "C" fn(
                        FormHandle,
                        Bitmap,
                        Page,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                    )
                ),
                page_to_dev: sym!(
                    handle,
                    "FPDF_PageToDevice",
                    unsafe extern "C" fn(
                        Page,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_double,
                        c_double,
                        *mut c_int,
                        *mut c_int,
                    ) -> c_int
                ),
                dev_to_page: sym!(
                    handle,
                    "FPDF_DeviceToPage",
                    unsafe extern "C" fn(
                        Page,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        c_int,
                        *mut c_double,
                        *mut c_double,
                    ) -> c_int
                ),
                text_load: sym!(
                    handle,
                    "FPDFText_LoadPage",
                    unsafe extern "C" fn(Page) -> TextPage
                ),
                text_close: sym!(handle, "FPDFText_ClosePage", unsafe extern "C" fn(TextPage)),
                text_count: sym!(
                    handle,
                    "FPDFText_CountChars",
                    unsafe extern "C" fn(TextPage) -> c_int
                ),
                text_get: sym!(
                    handle,
                    "FPDFText_GetText",
                    unsafe extern "C" fn(TextPage, c_int, c_int, *mut c_ushort) -> c_int
                ),
                text_box: sym!(
                    handle,
                    "FPDFText_GetCharBox",
                    unsafe extern "C" fn(
                        TextPage,
                        c_int,
                        *mut c_double,
                        *mut c_double,
                        *mut c_double,
                        *mut c_double,
                    ) -> c_int
                ),
                link_enum: sym!(
                    handle,
                    "FPDFLink_Enumerate",
                    unsafe extern "C" fn(Page, *mut c_int, *mut Link) -> c_int
                ),
                link_rect: sym!(
                    handle,
                    "FPDFLink_GetAnnotRect",
                    unsafe extern "C" fn(Link, *mut FsRectF) -> c_int
                ),
                link_dest: sym!(
                    handle,
                    "FPDFLink_GetDest",
                    unsafe extern "C" fn(Doc, Link) -> Dest
                ),
                link_action: sym!(
                    handle,
                    "FPDFLink_GetAction",
                    unsafe extern "C" fn(Link) -> Action
                ),
                action_type: sym!(
                    handle,
                    "FPDFAction_GetType",
                    unsafe extern "C" fn(Action) -> c_ulong
                ),
                action_dest: sym!(
                    handle,
                    "FPDFAction_GetDest",
                    unsafe extern "C" fn(Doc, Action) -> Dest
                ),
                action_uri: sym!(
                    handle,
                    "FPDFAction_GetURIPath",
                    unsafe extern "C" fn(Doc, Action, *mut c_void, c_ulong) -> c_ulong
                ),
                dest_page: sym!(
                    handle,
                    "FPDFDest_GetDestPageIndex",
                    unsafe extern "C" fn(Doc, Dest) -> c_int
                ),
                dest_loc: sym!(
                    handle,
                    "FPDFDest_GetLocationInPage",
                    unsafe extern "C" fn(
                        Dest,
                        *mut c_int,
                        *mut c_int,
                        *mut c_int,
                        *mut c_float,
                        *mut c_float,
                        *mut c_float,
                    ) -> c_int
                ),
                bm_first: sym!(
                    handle,
                    "FPDFBookmark_GetFirstChild",
                    unsafe extern "C" fn(Doc, Bookmark) -> Bookmark
                ),
                bm_next: sym!(
                    handle,
                    "FPDFBookmark_GetNextSibling",
                    unsafe extern "C" fn(Doc, Bookmark) -> Bookmark
                ),
                bm_title: sym!(
                    handle,
                    "FPDFBookmark_GetTitle",
                    unsafe extern "C" fn(Bookmark, *mut c_void, c_ulong) -> c_ulong
                ),
                bm_dest: sym!(
                    handle,
                    "FPDFBookmark_GetDest",
                    unsafe extern "C" fn(Doc, Bookmark) -> Dest
                ),
                bm_action: sym!(
                    handle,
                    "FPDFBookmark_GetAction",
                    unsafe extern "C" fn(Bookmark) -> Action
                ),
                form_init: sym!(
                    handle,
                    "FPDFDOC_InitFormFillEnvironment",
                    unsafe extern "C" fn(Doc, *mut FpdfFormFillInfo) -> FormHandle
                ),
                form_exit: sym!(
                    handle,
                    "FPDFDOC_ExitFormFillEnvironment",
                    unsafe extern "C" fn(FormHandle)
                ),
                form_after_load: sym!(
                    handle,
                    "FORM_OnAfterLoadPage",
                    unsafe extern "C" fn(Page, FormHandle)
                ),
                form_before_close: sym!(
                    handle,
                    "FORM_OnBeforeClosePage",
                    unsafe extern "C" fn(Page, FormHandle)
                ),
                form_focus_annot: sym!(
                    handle,
                    "FORM_SetFocusedAnnot",
                    unsafe extern "C" fn(FormHandle, Annot) -> c_int
                ),
                form_kill_focus: sym!(
                    handle,
                    "FORM_ForceToKillFocus",
                    unsafe extern "C" fn(FormHandle) -> c_int
                ),
                form_select_all: sym!(
                    handle,
                    "FORM_SelectAllText",
                    unsafe extern "C" fn(FormHandle, Page) -> c_int
                ),
                form_replace_sel: sym!(
                    handle,
                    "FORM_ReplaceSelection",
                    unsafe extern "C" fn(FormHandle, Page, *const c_ushort)
                ),
                form_on_char: sym!(
                    handle,
                    "FORM_OnChar",
                    unsafe extern "C" fn(FormHandle, Page, c_int, c_int) -> c_int
                ),
                form_set_idx_sel: sym!(
                    handle,
                    "FORM_SetIndexSelected",
                    unsafe extern "C" fn(FormHandle, Page, c_int, c_int) -> c_int
                ),
                annot_count: sym!(
                    handle,
                    "FPDFPage_GetAnnotCount",
                    unsafe extern "C" fn(Page) -> c_int
                ),
                annot_get: sym!(
                    handle,
                    "FPDFPage_GetAnnot",
                    unsafe extern "C" fn(Page, c_int) -> Annot
                ),
                annot_close: sym!(handle, "FPDFPage_CloseAnnot", unsafe extern "C" fn(Annot)),
                annot_create: sym!(
                    handle,
                    "FPDFPage_CreateAnnot",
                    unsafe extern "C" fn(Page, c_int) -> Annot
                ),
                annot_remove: sym!(
                    handle,
                    "FPDFPage_RemoveAnnot",
                    unsafe extern "C" fn(Page, c_int) -> c_int
                ),
                annot_subtype: sym!(
                    handle,
                    "FPDFAnnot_GetSubtype",
                    unsafe extern "C" fn(Annot) -> c_int
                ),
                annot_get_rect: sym!(
                    handle,
                    "FPDFAnnot_GetRect",
                    unsafe extern "C" fn(Annot, *mut FsRectF) -> c_int
                ),
                annot_set_rect: sym!(
                    handle,
                    "FPDFAnnot_SetRect",
                    unsafe extern "C" fn(Annot, *const FsRectF) -> c_int
                ),
                annot_get_color: sym!(
                    handle,
                    "FPDFAnnot_GetColor",
                    unsafe extern "C" fn(
                        Annot,
                        c_int,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                    ) -> c_int
                ),
                annot_set_color: sym!(
                    handle,
                    "FPDFAnnot_SetColor",
                    unsafe extern "C" fn(Annot, c_int, c_uint, c_uint, c_uint, c_uint) -> c_int
                ),
                annot_get_str: sym!(
                    handle,
                    "FPDFAnnot_GetStringValue",
                    unsafe extern "C" fn(Annot, *const c_char, *mut c_ushort, c_ulong) -> c_ulong
                ),
                annot_set_str: sym!(
                    handle,
                    "FPDFAnnot_SetStringValue",
                    unsafe extern "C" fn(Annot, *const c_char, *const c_ushort) -> c_int
                ),
                annot_get_num: sym!(
                    handle,
                    "FPDFAnnot_GetNumberValue",
                    unsafe extern "C" fn(Annot, *const c_char, *mut c_float) -> c_int
                ),
                annot_set_flags: sym!(
                    handle,
                    "FPDFAnnot_SetFlags",
                    unsafe extern "C" fn(Annot, c_int) -> c_int
                ),
                annot_set_border: sym!(
                    handle,
                    "FPDFAnnot_SetBorder",
                    unsafe extern "C" fn(Annot, c_float, c_float, c_float) -> c_int
                ),
                annot_count_quads: sym!(
                    handle,
                    "FPDFAnnot_CountAttachmentPoints",
                    unsafe extern "C" fn(Annot) -> usize
                ),
                annot_get_quad: sym!(
                    handle,
                    "FPDFAnnot_GetAttachmentPoints",
                    unsafe extern "C" fn(Annot, usize, *mut FsQuadPointsF) -> c_int
                ),
                annot_append_quad: sym!(
                    handle,
                    "FPDFAnnot_AppendAttachmentPoints",
                    unsafe extern "C" fn(Annot, *const FsQuadPointsF) -> c_int
                ),
                annot_set_quad: sym!(
                    handle,
                    "FPDFAnnot_SetAttachmentPoints",
                    unsafe extern "C" fn(Annot, usize, *const FsQuadPointsF) -> c_int
                ),
                annot_ink_count: sym!(
                    handle,
                    "FPDFAnnot_GetInkListCount",
                    unsafe extern "C" fn(Annot) -> c_ulong
                ),
                annot_ink_path: sym!(
                    handle,
                    "FPDFAnnot_GetInkListPath",
                    unsafe extern "C" fn(Annot, c_ulong, *mut FsPointF, usize) -> usize
                ),
                annot_ink_add: sym!(
                    handle,
                    "FPDFAnnot_AddInkStroke",
                    unsafe extern "C" fn(Annot, *const FsPointF, usize) -> c_int
                ),
                annot_ink_clear: sym!(
                    handle,
                    "FPDFAnnot_RemoveInkList",
                    unsafe extern "C" fn(Annot) -> c_int
                ),
                annot_append_obj: sym!(
                    handle,
                    "FPDFAnnot_AppendObject",
                    unsafe extern "C" fn(Annot, PageObj) -> c_int
                ),
                annot_obj_count: sym!(
                    handle,
                    "FPDFAnnot_GetObjectCount",
                    unsafe extern "C" fn(Annot) -> c_int
                ),
                annot_obj_get: sym!(
                    handle,
                    "FPDFAnnot_GetObject",
                    unsafe extern "C" fn(Annot, c_int) -> PageObj
                ),
                annot_obj_update: sym!(
                    handle,
                    "FPDFAnnot_UpdateObject",
                    unsafe extern "C" fn(Annot, PageObj) -> c_int
                ),
                annot_field_type: sym!(
                    handle,
                    "FPDFAnnot_GetFormFieldType",
                    unsafe extern "C" fn(FormHandle, Annot) -> c_int
                ),
                annot_field_flags: sym!(
                    handle,
                    "FPDFAnnot_GetFormFieldFlags",
                    unsafe extern "C" fn(FormHandle, Annot) -> c_int
                ),
                annot_field_name: sym!(
                    handle,
                    "FPDFAnnot_GetFormFieldName",
                    unsafe extern "C" fn(FormHandle, Annot, *mut c_ushort, c_ulong) -> c_ulong
                ),
                annot_field_alt: sym!(
                    handle,
                    "FPDFAnnot_GetFormFieldAlternateName",
                    unsafe extern "C" fn(FormHandle, Annot, *mut c_ushort, c_ulong) -> c_ulong
                ),
                annot_field_val: sym!(
                    handle,
                    "FPDFAnnot_GetFormFieldValue",
                    unsafe extern "C" fn(FormHandle, Annot, *mut c_ushort, c_ulong) -> c_ulong
                ),
                annot_is_checked: sym!(
                    handle,
                    "FPDFAnnot_IsChecked",
                    unsafe extern "C" fn(FormHandle, Annot) -> c_int
                ),
                annot_opt_count: sym!(
                    handle,
                    "FPDFAnnot_GetOptionCount",
                    unsafe extern "C" fn(FormHandle, Annot) -> c_int
                ),
                annot_opt_label: sym!(
                    handle,
                    "FPDFAnnot_GetOptionLabel",
                    unsafe extern "C" fn(
                        FormHandle,
                        Annot,
                        c_int,
                        *mut c_ushort,
                        c_ulong,
                    ) -> c_ulong
                ),
                font_load: sym!(
                    handle,
                    "FPDFText_LoadFont",
                    unsafe extern "C" fn(Doc, *const u8, u32, c_int, c_int) -> Font
                ),
                obj_create_text: sym!(
                    handle,
                    "FPDFPageObj_CreateTextObj",
                    unsafe extern "C" fn(Doc, Font, c_float) -> PageObj
                ),
                obj_set_text: sym!(
                    handle,
                    "FPDFText_SetText",
                    unsafe extern "C" fn(PageObj, *const c_ushort) -> c_int
                ),
                obj_new_image: sym!(
                    handle,
                    "FPDFPageObj_NewImageObj",
                    unsafe extern "C" fn(Doc) -> PageObj
                ),
                img_set_bmp: sym!(
                    handle,
                    "FPDFImageObj_SetBitmap",
                    unsafe extern "C" fn(*mut Page, c_int, PageObj, Bitmap) -> c_int
                ),
                img_load_jpeg_inline: sym!(
                    handle,
                    "FPDFImageObj_LoadJpegFileInline",
                    unsafe extern "C" fn(*mut Page, c_int, PageObj, *mut FpdfFileAccess) -> c_int
                ),
                img_set_mat: sym!(
                    handle,
                    "FPDFImageObj_SetMatrix",
                    unsafe extern "C" fn(
                        PageObj,
                        c_double,
                        c_double,
                        c_double,
                        c_double,
                        c_double,
                        c_double,
                    ) -> c_int
                ),
                img_get_bmp: sym!(
                    handle,
                    "FPDFImageObj_GetBitmap",
                    unsafe extern "C" fn(PageObj) -> Bitmap
                ),
                img_get_raw: sym!(
                    handle,
                    "FPDFImageObj_GetImageDataRaw",
                    unsafe extern "C" fn(PageObj, *mut c_void, c_ulong) -> c_ulong
                ),
                img_pixel_size: sym!(
                    handle,
                    "FPDFImageObj_GetImagePixelSize",
                    unsafe extern "C" fn(PageObj, *mut c_uint, *mut c_uint) -> c_int
                ),
                obj_new_path: sym!(
                    handle,
                    "FPDFPageObj_CreateNewPath",
                    unsafe extern "C" fn(c_float, c_float) -> PageObj
                ),
                path_move_to: sym!(
                    handle,
                    "FPDFPath_MoveTo",
                    unsafe extern "C" fn(PageObj, c_float, c_float) -> c_int
                ),
                path_line_to: sym!(
                    handle,
                    "FPDFPath_LineTo",
                    unsafe extern "C" fn(PageObj, c_float, c_float) -> c_int
                ),
                path_bezier_to: sym!(
                    handle,
                    "FPDFPath_BezierTo",
                    unsafe extern "C" fn(
                        PageObj,
                        c_float,
                        c_float,
                        c_float,
                        c_float,
                        c_float,
                        c_float,
                    ) -> c_int
                ),
                path_close: sym!(
                    handle,
                    "FPDFPath_Close",
                    unsafe extern "C" fn(PageObj) -> c_int
                ),
                path_draw_mode: sym!(
                    handle,
                    "FPDFPath_SetDrawMode",
                    unsafe extern "C" fn(PageObj, c_int, c_int) -> c_int
                ),
                obj_set_fill: sym!(
                    handle,
                    "FPDFPageObj_SetFillColor",
                    unsafe extern "C" fn(PageObj, c_uint, c_uint, c_uint, c_uint) -> c_int
                ),
                obj_get_fill: sym!(
                    handle,
                    "FPDFPageObj_GetFillColor",
                    unsafe extern "C" fn(
                        PageObj,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                    ) -> c_int
                ),
                obj_set_stroke: sym!(
                    handle,
                    "FPDFPageObj_SetStrokeColor",
                    unsafe extern "C" fn(PageObj, c_uint, c_uint, c_uint, c_uint) -> c_int
                ),
                obj_get_stroke: sym!(
                    handle,
                    "FPDFPageObj_GetStrokeColor",
                    unsafe extern "C" fn(
                        PageObj,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                    ) -> c_int
                ),
                obj_set_stroke_w: sym!(
                    handle,
                    "FPDFPageObj_SetStrokeWidth",
                    unsafe extern "C" fn(PageObj, c_float) -> c_int
                ),
                obj_transform: sym!(
                    handle,
                    "FPDFPageObj_Transform",
                    unsafe extern "C" fn(
                        PageObj,
                        c_double,
                        c_double,
                        c_double,
                        c_double,
                        c_double,
                        c_double,
                    )
                ),
                obj_bounds: sym!(
                    handle,
                    "FPDFPageObj_GetBounds",
                    unsafe extern "C" fn(
                        PageObj,
                        *mut c_float,
                        *mut c_float,
                        *mut c_float,
                        *mut c_float,
                    ) -> c_int
                ),
                obj_type: sym!(
                    handle,
                    "FPDFPageObj_GetType",
                    unsafe extern "C" fn(PageObj) -> c_int
                ),
                page_insert_obj: sym!(
                    handle,
                    "FPDFPage_InsertObject",
                    unsafe extern "C" fn(Page, PageObj)
                ),
                page_count_objs: sym!(
                    handle,
                    "FPDFPage_CountObjects",
                    unsafe extern "C" fn(Page) -> c_int
                ),
                page_get_obj: sym!(
                    handle,
                    "FPDFPage_GetObject",
                    unsafe extern "C" fn(Page, c_int) -> PageObj
                ),
            };
            (api.init)();
            Ok(api)
        }
    }

    pub(crate) fn save_doc_bytes(&self, doc: Doc) -> Result<Vec<u8>> {
        let mut writer = VecFileWrite {
            base: FpdfFileWrite {
                version: 1,
                write_block: write_block_vec,
            },
            out: Vec::new(),
        };
        // FPDF_REMOVE_SECURITY (3): outputs clean bytes for load_mem_doc / unprotect / re-encrypt with qpdf.
        let ok = unsafe { (self.save_as_copy)(doc, &mut writer.base, 3) };
        ensure!(
            ok != 0 && !writer.out.is_empty(),
            failure("damaged", nakar_language::t("Could not save PDF"))
        );
        Ok(writer.out)
    }

    pub(crate) fn load_jpeg_in_obj(
        &self,
        page_opt: Option<Page>,
        obj: PageObj,
        jpeg: &[u8],
    ) -> bool {
        let mut slice_ref: &[u8] = jpeg;
        let mut fa = FpdfFileAccess {
            m_file_length: jpeg.len() as c_ulong,
            m_get_block: get_block_slice,
            m_param: (&mut slice_ref as *mut &[u8]).cast(),
        };
        if let Some(p) = page_opt {
            let mut arr = [p];
            unsafe { (self.img_load_jpeg_inline)(arr.as_mut_ptr(), 1, obj, &mut fa) != 0 }
        } else {
            unsafe { (self.img_load_jpeg_inline)(ptr::null_mut(), 0, obj, &mut fa) != 0 }
        }
    }
}

/// Finds a system Sans TrueType font to embed accented characters, `ñ`, and € in text and forms.
pub(crate) fn sans_font_bytes() -> Option<&'static [u8]> {
    static FONT_BYTES: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    FONT_BYTES
        .get_or_init(|| {
            if let Ok(p) = env::var("NAKAR_FONT")
                && let Ok(b) = fs::read(&p)
            {
                return Some(b);
            }
            let dirs = [
                "/run/current-system/sw/share/fonts",
                "/usr/share/fonts",
                "/nix/store",
            ];
            let names = [
                "NotoSans-Regular.ttf",
                "DejaVuSans.ttf",
                "LiberationSans-Regular.ttf",
                "FreeSans.ttf",
            ];
            for root in &dirs[..2] {
                if let Some(found) = search_recursive_file(Path::new(root), &names, 4)
                    && let Ok(b) = fs::read(found)
                {
                    return Some(b);
                }
            }
            // On NixOS inside nix develop without /run/current-system fonts, look for noto/dejavu packages in /nix/store
            if let Ok(rd) = fs::read_dir("/nix/store") {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if (n.contains("noto-fonts")
                        || n.contains("dejavu-fonts")
                        || n.contains("liberation-fonts"))
                        && e.path().is_dir()
                        && let Some(found) = search_recursive_file(&e.path(), &names, 5)
                        && let Ok(b) = fs::read(found)
                    {
                        return Some(b);
                    }
                }
            }
            None
        })
        .as_deref()
}

fn search_recursive_file(dir: &Path, names: &[&str], depth: usize) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    let rd = fs::read_dir(dir).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_file() {
            if let Some(f) = p.file_name().and_then(|s| s.to_str())
                && names.contains(&f)
            {
                return Some(p);
            }
        } else if p.is_dir()
            && let Some(found) = search_recursive_file(&p, names, depth - 1)
        {
            return Some(found);
        }
    }
    None
}

pub struct PdfDoc<'a> {
    pub(crate) api: &'a PdfiumApi,
    pub(crate) doc: Doc,
    pub(crate) form_info: Box<FpdfFormFillInfo>,
    pub(crate) form: FormHandle,
    pub(crate) cached_font: Font,
    pub pages: usize,
    pub sizes: Vec<[f64; 2]>,
    pub(crate) base_file: File,
    pub(crate) source_path: PathBuf,
    pub(crate) password: Option<String>,
    pub(crate) office: bool,
    pub(crate) encrypted: bool,
    pub(crate) can_edit: bool,
    pub(crate) base_size: u64,
    pub(crate) base_mtime: i64,
    pub(crate) history: Vec<Vec<V>>,
    pub(crate) redo_stack: Vec<Vec<V>>,
    pub(crate) saved_at: Option<usize>,
    pub(crate) trashed_once: bool,
    pub(crate) op_seq: u64,
    pub(crate) session_assets: Option<tempfile::TempDir>,
    pub(crate) annot_pages: HashMap<String, usize>,
}

impl Drop for PdfDoc<'_> {
    fn drop(&mut self) {
        unsafe {
            if !self.form.is_null() {
                (self.api.form_exit)(self.form);
            }
            if !self.doc.is_null() {
                (self.api.close_doc)(self.doc);
            }
        }
    }
}

pub(crate) fn utf16_a_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub(crate) fn str_a_utf16_nul(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

fn url_safe(u: &str) -> bool {
    let low = u.trim().to_ascii_lowercase();
    low.starts_with("http://") || low.starts_with("https://") || low.starts_with("mailto:")
}

/// Writes an uncompressed 32-bit BGRA BMP (top-down, negative height) for instant loading in Qt.
fn write_bmp(path: &Path, w: i32, h: i32, stride: i32, data: &[u8]) -> Result<()> {
    let row_bytes = (w as usize) * 4;
    let img_size = row_bytes * (h as usize);
    let file_size = 54 + img_size;
    let mut hdr = [0u8; 54];
    hdr[0..2].copy_from_slice(b"BM");
    hdr[2..6].copy_from_slice(&(file_size as u32).to_le_bytes());
    hdr[10..14].copy_from_slice(&54u32.to_le_bytes());
    hdr[14..18].copy_from_slice(&40u32.to_le_bytes());
    hdr[18..22].copy_from_slice(&w.to_le_bytes());
    hdr[22..26].copy_from_slice(&(-h).to_le_bytes());
    hdr[26..28].copy_from_slice(&1u16.to_le_bytes());
    hdr[28..30].copy_from_slice(&32u16.to_le_bytes());
    hdr[34..38].copy_from_slice(&(img_size as u32).to_le_bytes());

    let mut f = File::create(path)?;
    f.write_all(&hdr)?;
    if stride as usize == row_bytes {
        f.write_all(&data[..img_size])?;
    } else {
        for y in 0..h as usize {
            let off = y * (stride as usize);
            f.write_all(&data[off..off + row_bytes])?;
        }
    }
    Ok(())
}

impl<'a> PdfDoc<'a> {
    pub fn open(
        api: &'a PdfiumApi,
        pdf_path: &Path,
        source: PathBuf,
        password: Option<&str>,
        office: bool,
    ) -> Result<(Self, V)> {
        let base_file = File::open(pdf_path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => failure("missing", nakar_language::t("Could not open file")),
            io::ErrorKind::PermissionDenied => {
                failure("perm", nakar_language::t("No permission to read the file"))
            }
            _ => e.into(),
        })?;
        let fd_path = format!("/proc/self/fd/{}", base_file.as_raw_fd());
        let c_path = CString::new(fd_path)?;
        let c_pw = password.and_then(|s| CString::new(s).ok());
        let doc = unsafe {
            (api.load_doc)(
                c_path.as_ptr(),
                c_pw.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
            )
        };
        if doc.is_null() {
            let err = unsafe { (api.last_error)() };
            match err {
                4 => bail!(failure(
                    "password",
                    nakar_language::t("This document requires a password")
                )),
                2 => bail!(failure("missing", nakar_language::t("Could not open file"))),
                3 => bail!(failure(
                    "damaged",
                    nakar_language::t("The PDF is damaged or invalid")
                )),
                5 => bail!(failure(
                    "perm",
                    nakar_language::t("Unsupported PDF security")
                )),
                _ => bail!(failure("damaged", nakar_language::t("Could not open PDF"))),
            }
        }

        let mut form_info = Box::new(FpdfFormFillInfo::default());
        let form = unsafe { (api.form_init)(doc, &mut *form_info) };

        let (pages, sizes) = Self::read_sizes(api, doc);

        let meta = |tag: &str| -> String {
            let Ok(ct) = CString::new(tag) else {
                return String::new();
            };
            let len = unsafe { (api.meta_text)(doc, ct.as_ptr(), ptr::null_mut(), 0) } as usize;
            if len < 2 {
                return String::new();
            }
            let mut buf = vec![0u16; len / 2 + 1];
            unsafe { (api.meta_text)(doc, ct.as_ptr(), buf.as_mut_ptr().cast(), len as c_ulong) };
            utf16_a_string(&buf)
        };

        let mut ver = 0i32;
        let pdf_ver = if unsafe { (api.file_version)(doc, &mut ver) } != 0 && ver > 0 {
            format!("{}.{}", ver / 10, ver % 10)
        } else {
            String::new()
        };
        let sec = unsafe { (api.sec_rev)(doc) };
        let encrypted = sec >= 0;
        let perms = unsafe { (api.doc_perms)(doc) };
        let can_copy = !encrypted || (perms & 0x10) != 0;
        let can_edit = !office && (!encrypted || (perms & 0x08) != 0);
        let has_form = unsafe { (api.form_type)(doc) } != 0;
        let signed = unsafe { (api.sig_count)(doc) } > 0;
        let has_outline = !unsafe { (api.bm_first)(doc, ptr::null_mut()) }.is_null();
        let (size, modified) = file_size_mtime(&source);

        let info = json!({
            "kind": "pdf",
            "pages": pages,
            "sizes": sizes,
            "title": meta("Title"),
            "author": meta("Author"),
            "created": meta("CreationDate"),
            "modified": modified,
            "size": size,
            "producer": meta("Producer"),
            "pdfVersion": pdf_ver,
            "encrypted": encrypted,
            "signed": signed,
            "canEdit": can_edit,
            "canCopy": can_copy,
            "hasForm": has_form,
            "hasOutline": has_outline,
            "source": source,
            "office": office,
        });

        Ok((
            Self {
                api,
                doc,
                form_info,
                form,
                cached_font: ptr::null_mut(),
                pages,
                sizes,
                base_file,
                source_path: source,
                password: password.map(ToString::to_string),
                office,
                encrypted,
                can_edit,
                base_size: size,
                base_mtime: modified,
                history: Vec::new(),
                redo_stack: Vec::new(),
                saved_at: Some(0),
                trashed_once: false,
                op_seq: 0,
                session_assets: None,
                annot_pages: HashMap::new(),
            },
            info,
        ))
    }

    pub(crate) fn read_sizes(api: &PdfiumApi, doc: Doc) -> (usize, Vec<[f64; 2]>) {
        let pages = unsafe { (api.page_count)(doc) }.max(0) as usize;
        let mut sizes = Vec::with_capacity(pages);
        for i in 0..pages {
            let mut sz = FsSizeF::default();
            let ok = unsafe { (api.page_size_f)(doc, i as c_int, &mut sz) };
            if ok != 0
                && sz.width.is_finite()
                && sz.height.is_finite()
                && sz.width > 0.0
                && sz.height > 0.0
            {
                sizes.push([
                    f64::from(sz.width).clamp(1.0, 144_000.0),
                    f64::from(sz.height).clamp(1.0, 144_000.0),
                ]);
            } else {
                sizes.push([612.0, 792.0]);
            }
        }
        (pages, sizes)
    }

    pub(crate) fn refresh_sizes(&mut self) {
        let (p, s) = Self::read_sizes(self.api, self.doc);
        self.pages = p;
        self.sizes = s;
    }

    pub(crate) fn replace_doc(&mut self, fresh: Doc) {
        unsafe {
            if !self.form.is_null() {
                (self.api.form_exit)(self.form);
            }
            if !self.doc.is_null() {
                (self.api.close_doc)(self.doc);
            }
            self.doc = fresh;
            self.cached_font = ptr::null_mut();
            self.form = (self.api.form_init)(self.doc, &mut *self.form_info);
        }
        self.refresh_sizes();
    }

    pub(crate) fn embedded_font(&mut self) -> Option<Font> {
        if !self.cached_font.is_null() {
            return Some(self.cached_font);
        }
        let bytes = sans_font_bytes()?;
        let f = unsafe {
            (self.api.font_load)(
                self.doc,
                bytes.as_ptr(),
                bytes.len() as u32,
                FPDF_FONT_TRUETYPE,
                1,
            )
        };
        if f.is_null() {
            None
        } else {
            self.cached_font = f;
            Some(f)
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn is_dirty(&self) -> bool {
        self.saved_at != Some(self.history.len())
    }

    /// Converts normalized coordinates (0..1, top-left origin) to PDF page coordinates.
    pub(crate) fn norm_a_pdf(&self, page: Page, nx: f64, ny: f64) -> (f64, f64) {
        let (mut px, mut py) = (0.0f64, 0.0f64);
        unsafe {
            (self.api.dev_to_page)(
                page,
                0,
                0,
                100_000,
                100_000,
                0,
                (nx * 100_000.0).round() as c_int,
                (ny * 100_000.0).round() as c_int,
                &mut px,
                &mut py,
            );
        }
        (px, py)
    }

    /// Converts a normalized rectangle [x, y, w, h] to FsRectF in PDF coordinates.
    pub(crate) fn norm_box_a_rect(&self, page: Page, b: [f64; 4]) -> FsRectF {
        let (x0, y0) = self.norm_a_pdf(page, b[0], b[1]);
        let (x1, y1) = self.norm_a_pdf(page, b[0] + b[2], b[1] + b[3]);
        FsRectF {
            left: x0.min(x1) as c_float,
            right: x0.max(x1) as c_float,
            bottom: y0.min(y1) as c_float,
            top: y0.max(y1) as c_float,
        }
    }

    /// Converts a PDF point to normalized coordinates (0..1, top-left origin).
    pub(crate) fn pdf_a_norm(&self, page: Page, px: f64, py: f64) -> (f64, f64) {
        let (mut dx, mut dy) = (0i32, 0i32);
        unsafe {
            (self.api.page_to_dev)(page, 0, 0, 100_000, 100_000, 0, px, py, &mut dx, &mut dy);
        }
        (
            (f64::from(dx) / 100_000.0).clamp(0.0, 1.0),
            (f64::from(dy) / 100_000.0).clamp(0.0, 1.0),
        )
    }

    /// Converts an FsRectF in PDF coordinates to a normalized box [x, y, w, h] (0..1).
    pub(crate) fn pdf_rect_a_norm(&self, page: Page, r: FsRectF) -> [f64; 4] {
        let (x0, y0) = self.pdf_a_norm(page, f64::from(r.left), f64::from(r.top));
        let (x1, y1) = self.pdf_a_norm(page, f64::from(r.right), f64::from(r.bottom));
        let nx0 = x0.min(x1);
        let ny0 = y0.min(y1);
        let nx1 = x0.max(x1);
        let ny1 = y0.max(y1);
        [nx0, ny0, (nx1 - nx0).max(0.0), (ny1 - ny0).max(0.0)]
    }

    pub(crate) fn render_bgra(
        &self,
        page_idx: usize,
        w_req: u32,
        h_req: Option<u32>,
        clip: Option<[f64; 4]>,
        night: bool,
    ) -> Result<(u32, u32, i32, Vec<u8>)> {
        ensure!(
            page_idx < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let page = unsafe { (self.api.load_page)(self.doc, page_idx as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );

        let pw = f64::from(unsafe { (self.api.page_width_f)(page) })
            .abs()
            .clamp(1.0, 144_000.0);
        let ph = f64::from(unsafe { (self.api.page_height_f)(page) })
            .abs()
            .clamp(1.0, 144_000.0);

        let w = w_req.clamp(16, 8192);
        let h = if let Some(hr) = h_req {
            hr.clamp(16, 8192)
        } else if let Some([_, _, cw, ch]) = clip {
            let ratio = (ph * ch.clamp(0.01, 1.0)) / (pw * cw.clamp(0.01, 1.0));
            ((f64::from(w) * ratio).round() as u32).clamp(16, 8192)
        } else {
            ((f64::from(w) * ph / pw).round() as u32).clamp(16, 8192)
        };

        let bmp = unsafe { (self.api.bmp_create)(w as c_int, h as c_int, 0) };
        if bmp.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "big",
                nakar_language::t("Could not allocate image for page")
            ));
        }

        unsafe {
            (self.api.bmp_fill)(bmp, 0, 0, w as c_int, h as c_int, 0xFFFF_FFFF);
            if let Some([cx, cy, cw, ch]) = clip {
                let cx = cx.clamp(0.0, 0.99);
                let cy = cy.clamp(0.0, 0.99);
                let cw = cw.clamp(0.01, 1.0 - cx);
                let ch = ch.clamp(0.01, 1.0 - cy);
                let sx = f64::from(w) / (pw * cw);
                let sy = f64::from(h) / (ph * ch);
                let mat = FsMatrix {
                    a: sx as c_float,
                    b: 0.0,
                    c: 0.0,
                    d: (-sy) as c_float,
                    e: (-cx * pw * sx) as c_float,
                    f: ((1.0 - cy) * ph * sy) as c_float,
                };
                let rect = FsRectF {
                    left: 0.0,
                    top: 0.0,
                    right: w as c_float,
                    bottom: h as c_float,
                };
                (self.api.render_bmp_mat)(bmp, page, &mat, &rect, FPDF_ANNOT);
            } else {
                (self.api.render_bmp)(bmp, page, 0, 0, w as c_int, h as c_int, 0, FPDF_ANNOT);
                if !self.form.is_null() {
                    (self.api.ffl_draw)(
                        self.form, bmp, page, 0, 0, w as c_int, h as c_int, 0, FPDF_ANNOT,
                    );
                }
            }
        }

        let buf = unsafe { (self.api.bmp_buf)(bmp) };
        let stride = unsafe { (self.api.bmp_stride)(bmp) };
        let total = (stride as usize) * (h as usize);
        let mut pixels = unsafe { std::slice::from_raw_parts(buf, total) }.to_vec();

        unsafe {
            (self.api.bmp_destroy)(bmp);
            (self.api.close_page)(page);
        }

        if night {
            for px in pixels.as_chunks_mut::<4>().0 {
                px[0] = 255 - px[0];
                px[1] = 255 - px[1];
                px[2] = 255 - px[2];
            }
        }

        Ok((w, h, stride, pixels))
    }

    pub fn paint(
        &self,
        page_idx: usize,
        w_req: u32,
        h_req: Option<u32>,
        clip: Option<[f64; 4]>,
        night: bool,
        out_path: &Path,
    ) -> Result<(u32, u32)> {
        let (w, h, stride, pixels) = self.render_bgra(page_idx, w_req, h_req, clip, night)?;
        write_bmp(out_path, w as i32, h as i32, stride, &pixels)?;
        Ok((w, h))
    }

    pub fn text(&self, page_idx: usize) -> Result<(String, Vec<i32>)> {
        ensure!(
            page_idx < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let page = unsafe { (self.api.load_page)(self.doc, page_idx as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let tp = unsafe { (self.api.text_load)(page) };
        if tp.is_null() {
            unsafe { (self.api.close_page)(page) };
            return Ok((String::new(), Vec::new()));
        }

        let n = unsafe { (self.api.text_count)(tp) }.max(0) as usize;
        if n == 0 {
            unsafe {
                (self.api.text_close)(tp);
                (self.api.close_page)(page);
            }
            return Ok((String::new(), Vec::new()));
        }

        let mut u16buf = vec![0u16; n + 1];
        let written =
            unsafe { (self.api.text_get)(tp, 0, n as c_int, u16buf.as_mut_ptr()) }.max(0) as usize;
        let current = written.saturating_sub(1).min(n);
        let text = String::from_utf16_lossy(&u16buf[..current]);

        let mut boxes = Vec::with_capacity(current * 4);
        for i in 0..current {
            let (mut l, mut r, mut b, mut t) = (0.0, 0.0, 0.0, 0.0);
            let ok = unsafe { (self.api.text_box)(tp, i as c_int, &mut l, &mut r, &mut b, &mut t) };
            if ok != 0 && (r - l).abs() > 0.01 && (t - b).abs() > 0.01 {
                let (mut x0, mut y0, mut x1, mut y1) = (0, 0, 0, 0);
                unsafe {
                    (self.api.page_to_dev)(page, 0, 0, 10_000, 10_000, 0, l, t, &mut x0, &mut y0);
                    (self.api.page_to_dev)(page, 0, 0, 10_000, 10_000, 0, r, b, &mut x1, &mut y1);
                }
                let bx0 = x0.min(x1).clamp(0, 10_000);
                let by0 = y0.min(y1).clamp(0, 10_000);
                let bx1 = x0.max(x1).clamp(0, 10_000);
                let by1 = y0.max(y1).clamp(0, 10_000);
                boxes.extend_from_slice(&[bx0, by0, bx1 - bx0, by1 - by0]);
            } else {
                boxes.extend_from_slice(&[0, 0, 0, 0]);
            }
        }

        unsafe {
            (self.api.text_close)(tp);
            (self.api.close_page)(page);
        }
        Ok((text, boxes))
    }

    pub fn links(&self, page_idx: usize) -> Result<Vec<V>> {
        ensure!(
            page_idx < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let page = unsafe { (self.api.load_page)(self.doc, page_idx as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );

        let mut out = Vec::new();
        let mut pos = 0i32;
        let mut link: Link = ptr::null_mut();
        while unsafe { (self.api.link_enum)(page, &mut pos, &mut link) } != 0 {
            if link.is_null() {
                continue;
            }
            let mut r = FsRectF::default();
            if unsafe { (self.api.link_rect)(link, &mut r) } == 0 {
                continue;
            }
            let box_n = self.pdf_rect_a_norm(page, r);
            let mut item = json!({"box": box_n});
            let dest = unsafe { (self.api.link_dest)(self.doc, link) };
            if !dest.is_null() {
                let p = unsafe { (self.api.dest_page)(self.doc, dest) };
                if p >= 0 {
                    item["page"] = json!(p);
                }
            } else {
                let act = unsafe { (self.api.link_action)(link) };
                if !act.is_null() {
                    let kind = unsafe { (self.api.action_type)(act) };
                    if kind == PDFACTION_GOTO {
                        let d = unsafe { (self.api.action_dest)(self.doc, act) };
                        if !d.is_null() {
                            let p = unsafe { (self.api.dest_page)(self.doc, d) };
                            if p >= 0 {
                                item["page"] = json!(p);
                            }
                        }
                    } else if kind == PDFACTION_URI {
                        let len =
                            unsafe { (self.api.action_uri)(self.doc, act, ptr::null_mut(), 0) }
                                as usize;
                        if len > 1 && len < 8192 {
                            let mut buf = vec![0u8; len];
                            unsafe {
                                (self.api.action_uri)(
                                    self.doc,
                                    act,
                                    buf.as_mut_ptr().cast(),
                                    len as c_ulong,
                                );
                            }
                            let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                            let uri = String::from_utf8_lossy(&buf[..end]).into_owned();
                            if url_safe(&uri) {
                                item["url"] = json!(uri);
                            }
                        }
                    }
                }
            }
            out.push(item);
        }

        unsafe { (self.api.close_page)(page) };
        Ok(out)
    }

    pub fn index(&self) -> Vec<V> {
        let mut out = Vec::new();
        self.walk_index(ptr::null_mut(), 0, &mut out);
        out
    }

    fn walk_index(&self, parent: Bookmark, depth: u32, out: &mut Vec<V>) {
        if depth > 32 || out.len() >= 10_000 {
            return;
        }
        let mut cur = unsafe { (self.api.bm_first)(self.doc, parent) };
        while !cur.is_null() && out.len() < 10_000 {
            let len = unsafe { (self.api.bm_title)(cur, ptr::null_mut(), 0) } as usize;
            let title = if (2..4096).contains(&len) {
                let mut buf = vec![0u16; len / 2 + 1];
                unsafe { (self.api.bm_title)(cur, buf.as_mut_ptr().cast(), len as c_ulong) };
                utf16_a_string(&buf)
            } else {
                String::new()
            };

            let mut dest = unsafe { (self.api.bm_dest)(self.doc, cur) };
            if dest.is_null() {
                let act = unsafe { (self.api.bm_action)(cur) };
                if !act.is_null() && unsafe { (self.api.action_type)(act) } == PDFACTION_GOTO {
                    dest = unsafe { (self.api.action_dest)(self.doc, act) };
                }
            }
            let mut page = -1i32;
            let mut y_norm = 0.0f64;
            if !dest.is_null() {
                page = unsafe { (self.api.dest_page)(self.doc, dest) };
                if page >= 0 && (page as usize) < self.sizes.len() {
                    let (mut hx, mut hy, mut hz) = (0, 0, 0);
                    let (mut x, mut y, mut z) = (0.0f32, 0.0f32, 0.0f32);
                    if unsafe {
                        (self.api.dest_loc)(dest, &mut hx, &mut hy, &mut hz, &mut x, &mut y, &mut z)
                    } != 0
                        && hy != 0
                    {
                        let ph = self.sizes[page as usize][1].max(1.0);
                        y_norm = (1.0 - f64::from(y) / ph).clamp(0.0, 1.0);
                    }
                }
            }

            out.push(json!({
                "t": title,
                "d": depth,
                "page": page.max(0),
                "y": (y_norm * 1000.0).round() / 1000.0,
            }));
            self.walk_index(cur, depth + 1, out);
            cur = unsafe { (self.api.bm_next)(self.doc, cur) };
        }
    }

    pub fn search(
        &self,
        q: &str,
        match_case: bool,
        whole: bool,
        cancel: &AtomicBool,
        req_id: Option<&V>,
        tick: &mut dyn FnMut(),
    ) -> Result<usize> {
        let needle = normalize_search(q, match_case);
        if needle.is_empty() {
            return Ok(0);
        }
        let mut total = 0usize;
        for pi in 0..self.pages {
            tick();
            if cancel.load(Ordering::Relaxed) {
                bail!(failure("cancelled", nakar_language::t("Search cancelled")));
            }
            let (text, boxes) = self.text(pi)?;
            if text.is_empty() {
                continue;
            }
            let hits = search_in_page(pi, &text, &boxes, &needle, match_case, whole);
            if !hits.is_empty() {
                total += hits.len();
                let mut msg = json!({"chunk": hits});
                if let Some(id_v) = req_id {
                    msg["id"] = id_v.clone();
                }
                emit(msg)?;
            }
        }
        Ok(total)
    }
}

pub fn fold_text(s: &str, match_case: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let base = if match_case {
            c
        } else {
            match c {
                'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
                'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
                'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
                'ñ' | 'Ñ' => 'n',
                '\u{0300}'..='\u{036f}' => continue,
                _ => {
                    for lc in c.to_lowercase() {
                        out.push(lc);
                    }
                    continue;
                }
            }
        };
        out.push(base);
    }
    out
}

fn normalize_search(s: &str, match_case: bool) -> String {
    let folded = fold_text(s, match_case);
    let mut out = String::with_capacity(folded.len());
    let mut prev_ws = true;
    for c in folded.chars() {
        if c.is_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(c);
            prev_ws = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn search_in_page(
    page: usize,
    text: &str,
    boxes: &[i32],
    needle: &str,
    match_case: bool,
    whole: bool,
) -> Vec<V> {
    let mut norm = String::with_capacity(text.len());
    let mut map_u16: Vec<usize> = Vec::with_capacity(text.len());
    let mut u16_pos = 0usize;
    let mut prev_ws = true;

    for ch in text.chars() {
        let ulen = ch.len_utf16();
        if ch.is_whitespace() {
            if !prev_ws {
                norm.push(' ');
                map_u16.push(u16_pos);
                prev_ws = true;
            }
        } else {
            let mut tmp = [0u8; 4];
            let s = ch.encode_utf8(&mut tmp);
            let piece = fold_text(s, match_case);
            for b in piece.as_bytes() {
                norm.push(*b as char);
                map_u16.push(u16_pos);
            }
            prev_ws = false;
        }
        u16_pos += ulen;
    }

    let mut hits = Vec::new();
    let mut start = 0usize;
    let u16_all: Vec<u16> = text.encode_utf16().collect();

    while let Some(rel) = norm[start..].find(needle) {
        let b0 = start + rel;
        let b1 = b0 + needle.len();
        start = b0 + needle.len().max(1);

        if whole {
            let before_ok = b0 == 0
                || !norm[..b0]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric);
            let after_ok =
                b1 >= norm.len() || !norm[b1..].chars().next().is_some_and(char::is_alphanumeric);
            if !before_ok || !after_ok {
                continue;
            }
        }

        let u0 = *map_u16.get(b0).unwrap_or(&0);
        let u1 = map_u16
            .get(b1.saturating_sub(1))
            .map_or(u0 + 1, |&x| x + 1)
            .min(u16_all.len());

        let mut line_boxes: Vec<[f64; 4]> = Vec::new();
        let mut cur: Option<[i32; 4]> = None;
        for ui in u0..u1 {
            if ui * 4 + 3 >= boxes.len() {
                break;
            }
            let (bx, by, bw, bh) = (
                boxes[ui * 4],
                boxes[ui * 4 + 1],
                boxes[ui * 4 + 2],
                boxes[ui * 4 + 3],
            );
            if bw == 0 && bh == 0 {
                continue;
            }
            let (x0, y0, x1, y1) = (bx, by, bx + bw, by + bh);
            match &mut cur {
                Some(c) if (y0 - c[1]).abs() <= bh.max(80) && x0 >= c[0] - 200 => {
                    c[0] = c[0].min(x0);
                    c[1] = c[1].min(y0);
                    c[2] = c[2].max(x1);
                    c[3] = c[3].max(y1);
                }
                Some(c) => {
                    line_boxes.push([
                        f64::from(c[0]) / 10_000.0,
                        f64::from(c[1]) / 10_000.0,
                        f64::from(c[2] - c[0]) / 10_000.0,
                        f64::from(c[3] - c[1]) / 10_000.0,
                    ]);
                    cur = Some([x0, y0, x1, y1]);
                }
                None => cur = Some([x0, y0, x1, y1]),
            }
        }
        if let Some(c) = cur {
            line_boxes.push([
                f64::from(c[0]) / 10_000.0,
                f64::from(c[1]) / 10_000.0,
                f64::from(c[2] - c[0]) / 10_000.0,
                f64::from(c[3] - c[1]) / 10_000.0,
            ]);
        }

        let ctx_start = u0.saturating_sub(32);
        let ctx_end = (u1 + 32).min(u16_all.len());
        let before = String::from_utf16_lossy(&u16_all[ctx_start..u0]).replace(['\r', '\n'], " ");
        let hit = String::from_utf16_lossy(&u16_all[u0..u1]).replace(['\r', '\n'], " ");
        let after = String::from_utf16_lossy(&u16_all[u1..ctx_end]).replace(['\r', '\n'], " ");

        hits.push(json!({
            "page": page,
            "boxes": line_boxes,
            "before": before,
            "hit": hit,
            "after": after,
        }));
    }
    hits
}
