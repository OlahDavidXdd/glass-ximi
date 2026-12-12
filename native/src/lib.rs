use jni::objects::{JClass, JIntArray};
use jni::sys::jintArray;
use jni::JNIEnv;
use std::ptr;

fn channel_distance(a: u32, b: u32) -> u32 {
    let dr = ((a >> 16) & 255).abs_diff((b >> 16) & 255);
    let dg = ((a >> 8) & 255).abs_diff((b >> 8) & 255);
    let db = (a & 255).abs_diff(b & 255);
    dr.max(dg).max(db)
}

fn silver_pixels(source: &[i32], size: usize) -> Option<Vec<i32>> {
    let count = size.checked_mul(size)?;
    if size == 0 || source.len() != count {
        return None;
    }

    let mut out: Vec<i32> = source.to_vec();
    let background = source[0] as u32;
    let mut flat = (background >> 24) > 240;
    for corner in [size - 1, size * (size - 1), size * size - 1] {
        let color = source[corner] as u32;
        flat &= (color >> 24) > 240 && channel_distance(background, color) < 38;
    }

    if flat {
        let mut removed = vec![false; count];
        let mut queue = Vec::with_capacity(count);
        for i in 0..size {
            for index in [i, (size - 1) * size + i, i * size, i * size + size - 1] {
                if !removed[index] && channel_distance(background, source[index] as u32) < 54 {
                    removed[index] = true;
                    queue.push(index);
                }
            }
        }

        let mut read = 0;
        while read < queue.len() {
            let p = queue[read];
            read += 1;
            let x = p % size;
            let y = p / size;
            let neighbors = [
                if x > 0 { Some(p - 1) } else { None },
                if x + 1 < size { Some(p + 1) } else { None },
                if y > 0 { Some(p - size) } else { None },
                if y + 1 < size { Some(p + size) } else { None },
            ];
            for next in neighbors.into_iter().flatten() {
                if !removed[next] && channel_distance(background, source[next] as u32) < 54 {
                    removed[next] = true;
                    queue.push(next);
                }
            }
        }

        let remaining = count - queue.len();
        if remaining > count / 100 && remaining < count * 9 / 10 {
            for (index, is_removed) in removed.into_iter().enumerate() {
                if is_removed {
                    out[index] = 0;
                }
            }
        }
    }

    for pixel in &mut out {
        let color = *pixel as u32;
        let alpha = color >> 24;
        if alpha == 0 {
            continue;
        }
        let luma = ((((color >> 16) & 255) * 54
            + ((color >> 8) & 255) * 183
            + (color & 255) * 19)
            >> 8) as u32;
        let silver = 214 + (luma * 36 / 255);
        *pixel = ((alpha << 24) | (silver << 16) | (silver << 8) | silver) as i32;
    }
    Some(out)
}

#[no_mangle]
pub extern "system" fn Java_io_github_devarix_kashiglass_NativeAutoIconPixels_nativeSilver(
    env: JNIEnv,
    _class: JClass,
    source: JIntArray,
    size: i32,
) -> jintArray {
    let result = (|| -> jni::errors::Result<jintArray> {
        if size <= 0 {
            return Ok(ptr::null_mut());
        }
        let len = env.get_array_length(&source)? as usize;
        let size = size as usize;
        if size.checked_mul(size) != Some(len) {
            return Ok(ptr::null_mut());
        }
        let mut input = vec![0_i32; len];
        env.get_int_array_region(&source, 0, &mut input)?;
        let Some(output) = silver_pixels(&input, size) else {
            return Ok(ptr::null_mut());
        };
        // Like the Java fallback, leave the caller's array untouched.
        let result = env.new_int_array(len as i32)?;
        env.set_int_array_region(&result, 0, &output)?;
        Ok(result.into_raw())
    })();
    result.unwrap_or(ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::silver_pixels;

    #[test]
    fn removes_connected_flat_background_and_preserves_foreground() {
        let mut source = vec![0xff003399_u32 as i32; 100];
        source[44] = -1;
        source[45] = -1;
        source[54] = -1;
        source[55] = -1;
        let result = silver_pixels(&source, 10).unwrap();
        assert_eq!(result[0], 0);
        assert_eq!(result[44] as u32 >> 24, 255);
        assert_eq!(source[0] as u32, 0xff003399);
    }

    #[test]
    fn transparent_pixels_keep_alpha_and_visible_pixels_become_gray() {
        let source = [0, 0x8080ff00_u32 as i32, 0xff0000ff_u32 as i32, 0];
        let result = silver_pixels(&source, 2).unwrap();
        assert_eq!(result[0], 0);
        assert_eq!(result[1] as u32 >> 24, 128);
        for pixel in result.into_iter().filter(|pixel| (*pixel as u32 >> 24) > 0) {
            let color = pixel as u32;
            assert_eq!((color >> 16) & 255, (color >> 8) & 255);
            assert_eq!((color >> 8) & 255, color & 255);
        }
    }

    #[test]
    fn uniform_artwork_is_not_removed() {
        let source = vec![-1; 100];
        let result = silver_pixels(&source, 10).unwrap();
        assert!(result.iter().all(|pixel| (*pixel as u32 >> 24) == 255));
    }

    #[test]
    fn rejects_invalid_dimensions() {
        assert!(silver_pixels(&[1, 2, 3], 2).is_none());
        assert!(silver_pixels(&[], 0).is_none());
    }
}
