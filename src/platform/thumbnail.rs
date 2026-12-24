use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Thumbnail {
    pub picture: Option<PathBuf>,
    pub length: Option<String>,
}

pub async fn load_thumbnail(path: PathBuf) -> Thumbnail {
    let (done, result) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = done.send_blocking(create(&path));
    });
    result.recv().await.unwrap_or_default()
}

#[cfg_attr(not(windows), allow(dead_code))]
fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 { format!("{hours}:{minutes:02}:{seconds:02}") } else { format!("{minutes}:{seconds:02}") }
}

#[cfg(windows)]
fn create(path: &Path) -> Thumbnail {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return Thumbnail::default();
        }
        let thumbnail = from_windows(path).unwrap_or_default();
        CoUninitialize();
        thumbnail
    }
}

#[cfg(windows)]
unsafe fn from_windows(path: &Path) -> windows::core::Result<Thumbnail> {
    use windows::Win32::Foundation::{PROPERTYKEY, SIZE};
    use windows::Win32::Graphics::Gdi::DeleteObject;
    use windows::Win32::UI::Shell::*;
    use windows::core::{GUID, HSTRING, Interface};

    const DURATION: PROPERTYKEY =
        PROPERTYKEY { fmtid: GUID::from_u128(0x64440490_4c8b_11d1_8b70_080036b11a03), pid: 3 };

    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        let length = item.GetUInt64(&DURATION).ok().map(|steps| clock(steps / 10_000_000));

        let png = crate::platform::icon_files::cache_file(path, "preview");
        if !png.exists() {
            let size = SIZE { cx: 800, cy: 800 };
            let bitmap =
                item.cast::<IShellItemImageFactory>()?.GetImage(size, SIIGBF_BIGGERSIZEOK | SIIGBF_THUMBNAILONLY);
            let saved = bitmap.ok().and_then(|bitmap| {
                let saved = save(bitmap, &png);
                let _ = DeleteObject(bitmap.into());
                saved
            });
            if saved.is_none() {
                return Ok(Thumbnail { picture: None, length });
            }
        }
        Ok(Thumbnail { picture: Some(png), length })
    }
}

#[cfg(windows)]
unsafe fn save(bitmap: windows::Win32::Graphics::Gdi::HBITMAP, png: &Path) -> Option<()> {
    use windows::Win32::Graphics::Gdi::*;

    unsafe {
        let mut info = BITMAP::default();
        GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut info as *mut BITMAP as *mut _));
        let (width, height) = (info.bmWidth, info.bmHeight.abs());
        if width <= 0 || height <= 0 {
            return None;
        }
        let mut format = BITMAPINFO::default();
        format.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        format.bmiHeader.biWidth = width;
        format.bmiHeader.biHeight = -height;
        format.bmiHeader.biPlanes = 1;
        format.bmiHeader.biBitCount = 32;
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        let screen = GetDC(None);
        let data = Some(pixels.as_mut_ptr() as *mut _);
        let lines = GetDIBits(screen, bitmap, 0, height as u32, data, &mut format, DIB_RGB_COLORS);
        ReleaseDC(None, screen);
        if lines == 0 {
            return None;
        }
        let no_alpha = pixels.chunks_exact(4).all(|pixel| pixel[3] == 0);
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.swap(0, 2);
            if no_alpha {
                pixel[3] = 255;
            }
        }
        image::save_buffer(png, &pixels, width as u32, height as u32, image::ExtendedColorType::Rgba8).ok()
    }
}

#[cfg(not(windows))]
fn create(_: &Path) -> Thumbnail {
    Thumbnail::default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn clock() {
        assert_eq!(super::clock(75), "1:15");
        assert_eq!(super::clock(3675), "1:01:15");
    }
}
