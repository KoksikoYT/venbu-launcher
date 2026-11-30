//! Desktop icon cropped from the approved black-and-gold Venbu artwork.
pub fn rgba(size:usize)->Vec<u8>{
 let src=image::load_from_memory_with_format(include_bytes!("../../../branding/venbu-icon.png"),image::ImageFormat::Png).expect("valid embedded Venbu PNG").into_rgba8();
 if src.width()==size as u32&&src.height()==size as u32{return src.into_raw()}
 image::imageops::resize(&src,size as u32,size as u32,image::imageops::FilterType::Lanczos3).into_raw()
}
#[cfg(test)]mod tests{use super::*;#[test]fn icon_pixels(){for n in [16,24,32,48,64,96,128,256]{let b=rgba(n);assert_eq!(b.len(),n*n*4);assert!(b.chunks_exact(4).any(|p|p[0]>180&&p[1]>100&&p[2]<110&&p[3]==255));assert!(b[0]<20&&b[1]<20&&b[2]<20);}}}
