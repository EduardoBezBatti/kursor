use image::imageops::FilterType;
use std::mem::size_of;
use std::path::Path;
use windows::Win32::Foundation::BOOL;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HDC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, SetSystemCursor, SystemParametersInfoW, HCURSOR, ICONINFO, OCR_NORMAL,
    SPI_SETCURSORS, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

#[derive(Debug, Clone, Copy)]
pub struct BuiltinCursorInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub preview_fill: [u8; 3],
    pub preview_stroke: [u8; 3],
}

pub const BUILTIN_CURSORS: &[BuiltinCursorInfo] = &[
    BuiltinCursorInfo {
        id: "builtin:neon_arrow",
        name: "Seta Esmeralda",
        preview_fill: [18, 22, 28],
        preview_stroke: [0, 230, 118],
    },
    BuiltinCursorInfo {
        id: "builtin:minimal_white",
        name: "Seta Branca",
        preview_fill: [250, 250, 252],
        preview_stroke: [18, 20, 26],
    },
    BuiltinCursorInfo {
        id: "builtin:obsidian_arrow",
        name: "Seta Obsidian",
        preview_fill: [16, 18, 24],
        preview_stroke: [240, 244, 248],
    },
    BuiltinCursorInfo {
        id: "builtin:cyber_arrow",
        name: "Seta Cyberpunk",
        preview_fill: [20, 14, 38],
        preview_stroke: [255, 46, 151],
    },
    BuiltinCursorInfo {
        id: "builtin:cyan_arrow",
        name: "Seta Frost Cyan",
        preview_fill: [18, 28, 38],
        preview_stroke: [96, 216, 255],
    },
    BuiltinCursorInfo {
        id: "builtin:crosshair",
        name: "Mira Precisão",
        preview_fill: [0, 230, 118],
        preview_stroke: [15, 18, 24],
    },
    BuiltinCursorInfo {
        id: "builtin:ring",
        name: "Anel Minimal",
        preview_fill: [0, 230, 118],
        preview_stroke: [15, 18, 24],
    },
    BuiltinCursorInfo {
        id: "builtin:dot",
        name: "Ponto Gamer",
        preview_fill: [255, 71, 87],
        preview_stroke: [255, 255, 255],
    },
];

#[derive(Clone)]
pub struct CachedCursor {
    pub width: u32,
    pub height: u32,
    pub hotspot_x: u32,
    pub hotspot_y: u32,
    /// Premultiplied BGRA pixels, top-down
    pub bgra: Vec<u8>,
    /// Straight RGBA pixels for UI preview
    pub rgba: Vec<u8>,
}

fn rgba_to_cached(rgba: Vec<u8>, width: u32, height: u32, hotspot_x: u32, hotspot_y: u32) -> CachedCursor {
    let mut bgra = Vec::with_capacity(rgba.len());
    for px in rgba.chunks_exact(4) {
        let r = px[0] as u16;
        let g = px[1] as u16;
        let b = px[2] as u16;
        let a = px[3] as u16;
        let pr = ((r * a + 127) / 255) as u8;
        let pg = ((g * a + 127) / 255) as u8;
        let pb = ((b * a + 127) / 255) as u8;
        bgra.push(pb);
        bgra.push(pg);
        bgra.push(pr);
        bgra.push(a as u8);
    }
    CachedCursor {
        width,
        height,
        hotspot_x,
        hotspot_y,
        bgra,
        rgba,
    }
}

/// Loads either a built-in cursor (`"builtin:..."`) or a custom PNG file path.
pub fn load_cursor_spec(spec: &str, size: u32) -> Result<CachedCursor, String> {
    let trimmed = spec.trim();
    if trimmed.starts_with("builtin:") {
        return render_builtin_cursor(trimmed, size);
    }
    load_cursor_png(trimmed, size)
}

/// Loads a PNG file, scales it to fit `size x size` preserving aspect ratio.
pub fn load_cursor_png<P: AsRef<Path>>(path: P, size: u32) -> Result<CachedCursor, String> {
    let target = size.clamp(16, 128);
    let img = image::open(path.as_ref())
        .map_err(|e| format!("Não foi possível abrir o PNG: {e}"))?
        .to_rgba8();

    let (orig_w, orig_h) = img.dimensions();
    if orig_w == 0 || orig_h == 0 {
        return Err("Imagem PNG vazia.".to_string());
    }

    let resized = if orig_w != target || orig_h != target {
        let scale = (target as f32 / orig_w as f32).min(target as f32 / orig_h as f32);
        let new_w = ((orig_w as f32 * scale).round() as u32).max(1);
        let new_h = ((orig_h as f32 * scale).round() as u32).max(1);
        let scaled = image::imageops::resize(&img, new_w, new_h, FilterType::Lanczos3);
        let mut canvas = image::RgbaImage::new(target, target);
        image::imageops::overlay(&mut canvas, &scaled, 0, 0);
        canvas
    } else {
        img
    };

    let (w, h) = resized.dimensions();
    Ok(rgba_to_cached(resized.into_raw(), w, h, 0, 0))
}

fn point_in_poly(px: f32, py: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        let intersect = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / ((yj - yi) + 1e-9) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let dx = bx - ax;
    let dy = by - ay;
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq > 1e-9 {
        (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = ax + t * dx;
    let cy = ay + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

fn dist_to_poly_edges(px: f32, py: f32, poly: &[(f32, f32)]) -> f32 {
    let mut min_d = f32::MAX;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        min_d = min_d.min(dist_to_segment(px, py, a.0, a.1, b.0, b.1));
    }
    min_d
}

fn render_arrow(size: u32, fill: [u8; 3], stroke: [u8; 3]) -> CachedCursor {
    // Classic sharp modern pointer normalized in [0, 1]
    let poly: &[(f32, f32)] = &[
        (0.06, 0.04),
        (0.06, 0.86),
        (0.26, 0.67),
        (0.41, 0.94),
        (0.53, 0.89),
        (0.38, 0.62),
        (0.66, 0.60),
    ];

    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let stroke_w = 0.055;
    let ss = 2; // 2x2 supersampling for crisp anti-aliasing

    for y in 0..size {
        for x in 0..size {
            let mut r_acc = 0.0f32;
            let mut g_acc = 0.0f32;
            let mut b_acc = 0.0f32;
            let mut a_acc = 0.0f32;

            for sy in 0..ss {
                for sx in 0..ss {
                    let u = (x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32;
                    let v = (y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32;
                    let inside = point_in_poly(u, v, poly);
                    let edge_d = dist_to_poly_edges(u, v, poly);

                    if edge_d <= stroke_w {
                        r_acc += stroke[0] as f32;
                        g_acc += stroke[1] as f32;
                        b_acc += stroke[2] as f32;
                        a_acc += 255.0;
                    } else if inside {
                        r_acc += fill[0] as f32;
                        g_acc += fill[1] as f32;
                        b_acc += fill[2] as f32;
                        a_acc += 255.0;
                    }
                }
            }

            let samples = (ss * ss) as f32;
            let a = (a_acc / samples).round() as u8;
            let idx = ((y * size + x) * 4) as usize;
            if a > 0 {
                rgba[idx] = (r_acc / (a_acc / 255.0)).clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (g_acc / (a_acc / 255.0)).clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (b_acc / (a_acc / 255.0)).clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = a;
            }
        }
    }

    let hx = (0.06 * size as f32).round() as u32;
    let hy = (0.04 * size as f32).round() as u32;
    rgba_to_cached(rgba, size, size, hx, hy)
}

fn render_crosshair(size: u32, color: [u8; 3], outline: [u8; 3]) -> CachedCursor {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let c = size as f32 * 0.5;
    let arm_outer = size as f32 * 0.44;
    let arm_inner = size as f32 * 0.16;
    let half_w = (size as f32 * 0.045).max(1.0);
    let dot_r = (size as f32 * 0.06).max(1.2);

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - c).abs();
            let dy = (y as f32 + 0.5 - c).abs();
            let dist = (dx * dx + dy * dy).sqrt();

            let on_h = dy <= half_w && dx >= arm_inner && dx <= arm_outer;
            let on_v = dx <= half_w && dy >= arm_inner && dy <= arm_outer;
            let on_dot = dist <= dot_r;

            let out_h = dy <= half_w + 1.1 && dx >= arm_inner - 1.1 && dx <= arm_outer + 1.1;
            let out_v = dx <= half_w + 1.1 && dy >= arm_inner - 1.1 && dy <= arm_outer + 1.1;
            let out_dot = dist <= dot_r + 1.1;

            let idx = ((y * size + x) * 4) as usize;
            if on_h || on_v || on_dot {
                rgba[idx] = color[0];
                rgba[idx + 1] = color[1];
                rgba[idx + 2] = color[2];
                rgba[idx + 3] = 255;
            } else if out_h || out_v || out_dot {
                rgba[idx] = outline[0];
                rgba[idx + 1] = outline[1];
                rgba[idx + 2] = outline[2];
                rgba[idx + 3] = 220;
            }
        }
    }

    rgba_to_cached(rgba, size, size, size / 2, size / 2)
}

fn render_ring(size: u32, color: [u8; 3], outline: [u8; 3]) -> CachedCursor {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let c = size as f32 * 0.5;
    let r_mid = size as f32 * 0.34;
    let thick = (size as f32 * 0.065).max(1.3);
    let dot_r = (size as f32 * 0.065).max(1.4);

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - c;
            let dy = y as f32 + 0.5 - c;
            let dist = (dx * dx + dy * dy).sqrt();
            let ring_d = (dist - r_mid).abs();

            let idx = ((y * size + x) * 4) as usize;
            if ring_d <= thick || dist <= dot_r {
                rgba[idx] = color[0];
                rgba[idx + 1] = color[1];
                rgba[idx + 2] = color[2];
                rgba[idx + 3] = 255;
            } else if ring_d <= thick + 1.2 || dist <= dot_r + 1.1 {
                rgba[idx] = outline[0];
                rgba[idx + 1] = outline[1];
                rgba[idx + 2] = outline[2];
                rgba[idx + 3] = 210;
            }
        }
    }

    rgba_to_cached(rgba, size, size, size / 2, size / 2)
}

fn render_dot(size: u32, fill: [u8; 3], stroke: [u8; 3]) -> CachedCursor {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let c = size as f32 * 0.5;
    let r_inner = (size as f32 * 0.19).max(3.0);
    let r_outer = r_inner + (size as f32 * 0.07).max(1.5);

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - c;
            let dy = y as f32 + 0.5 - c;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;
            if dist <= r_inner {
                rgba[idx] = fill[0];
                rgba[idx + 1] = fill[1];
                rgba[idx + 2] = fill[2];
                rgba[idx + 3] = 255;
            } else if dist <= r_outer {
                rgba[idx] = stroke[0];
                rgba[idx + 1] = stroke[1];
                rgba[idx + 2] = stroke[2];
                rgba[idx + 3] = 240;
            }
        }
    }

    rgba_to_cached(rgba, size, size, size / 2, size / 2)
}

pub fn render_builtin_cursor(id: &str, size: u32) -> Result<CachedCursor, String> {
    let s = size.clamp(16, 128);
    match id {
        "builtin:neon_arrow" => Ok(render_arrow(s, [18, 22, 28], [0, 230, 118])),
        "builtin:minimal_white" => Ok(render_arrow(s, [250, 250, 252], [18, 20, 26])),
        "builtin:obsidian_arrow" => Ok(render_arrow(s, [16, 18, 24], [240, 244, 248])),
        "builtin:cyber_arrow" => Ok(render_arrow(s, [20, 14, 38], [255, 46, 151])),
        "builtin:cyan_arrow" => Ok(render_arrow(s, [18, 28, 38], [96, 216, 255])),
        "builtin:crosshair" => Ok(render_crosshair(s, [0, 230, 118], [15, 18, 24])),
        "builtin:ring" => Ok(render_ring(s, [0, 230, 118], [15, 18, 24])),
        "builtin:dot" => Ok(render_dot(s, [255, 71, 87], [255, 255, 255])),
        _ => Err(format!("Cursor interno desconhecido: {id}")),
    }
}

/// Applies the cached cursor as the Windows system normal pointer (`OCR_NORMAL`).
pub fn apply_system_cursor(cursor: &CachedCursor) -> Result<(), String> {
    unsafe {
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: cursor.width as i32,
            biHeight: -(cursor.height as i32), // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };

        let mut bits_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbm_color = CreateDIBSection(
            HDC::default(),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            None,
            0,
        )
        .map_err(|e| format!("CreateDIBSection falhou: {e}"))?;

        if bits_ptr.is_null() {
            let _ = DeleteObject(hbm_color);
            return Err("Buffer DIB nulo.".to_string());
        }

        std::ptr::copy_nonoverlapping(
            cursor.bgra.as_ptr(),
            bits_ptr as *mut u8,
            cursor.bgra.len(),
        );

        let hbm_mask = CreateBitmap(cursor.width as i32, cursor.height as i32, 1, 1, None);
        let icon_info = ICONINFO {
            fIcon: BOOL(0), // FALSE = cursor
            xHotspot: cursor.hotspot_x,
            yHotspot: cursor.hotspot_y,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };

        let hicon = CreateIconIndirect(&icon_info)
            .map_err(|e| format!("CreateIconIndirect falhou: {e}"))?;

        let _ = DeleteObject(hbm_mask);
        let _ = DeleteObject(hbm_color);

        let hcursor = HCURSOR(hicon.0);
        SetSystemCursor(hcursor, OCR_NORMAL)
            .map_err(|e| format!("SetSystemCursor falhou: {e}"))?;
        Ok(())
    }
}

/// Restores all default Windows system cursors immediately.
pub fn restore_system_cursors() {
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETCURSORS,
            0,
            None,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
}
