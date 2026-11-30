//! Original Venbu mark: a faceted gold V on a graphite rounded square.
pub const GOLD:[u8;3]=[255,204,0];
const LEFT:&[(f32,f32)]=&[(44.,54.),(86.,54.),(128.,145.),(128.,211.)];
const RIGHT:&[(f32,f32)]=&[(128.,145.),(170.,54.),(212.,54.),(128.,211.)];
fn polygon(x:f32,y:f32,pts:&[(f32,f32)])->bool{
 let mut inside=false;let mut j=pts.len()-1;
 for i in 0..pts.len(){let (ax,ay)=pts[i];let (bx,by)=pts[j];if (ay>y)!=(by>y)&&x<(bx-ax)*(y-ay)/(by-ay)+ax{inside=!inside}j=i;}inside
}
fn rounded(x:f32,y:f32,inset:f32,r:f32)->bool{
 let cx=x.clamp(inset+r,256.-inset-r);let cy=y.clamp(inset+r,256.-inset-r);
 (x-cx)*(x-cx)+(y-cy)*(y-cy)<=r*r
}
fn pixel(x:f32,y:f32)->[u8;4]{
 if !rounded(x,y,5.,43.){return [0,0,0,0]}
 if !rounded(x,y,9.,39.){return [63,55,25,255]}
 if polygon(x,y,LEFT){let t=((y-54.)/157.).clamp(0.,1.);return [255,(222.-32.*t) as u8,(46.-46.*t) as u8,255]}
 if polygon(x,y,RIGHT){let t=((y-54.)/157.).clamp(0.,1.);return [255,(197.-35.*t) as u8,0,255]}
 let t=(y/256.).clamp(0.,1.);let v=(27.-12.*t) as u8;[v,v,v-2,255]
}
pub fn rgba(size:usize)->Vec<u8>{
 let mut out=Vec::with_capacity(size*size*4);
 // Supersample in premultiplied space, then return straight-alpha RGBA.
 for y in 0..size{for x in 0..size{
  let mut sum=[0u32;4];for sy in 0..4{for sx in 0..4{
   let p=pixel((x as f32+(sx as f32+0.5)/4.)*256./size as f32,(y as f32+(sy as f32+0.5)/4.)*256./size as f32);
   for c in 0..3{sum[c]+=p[c] as u32*p[3] as u32;}sum[3]+=p[3] as u32;
  }}
  if sum[3]==0{out.extend_from_slice(&[0,0,0,0]);}else{out.extend_from_slice(&[(sum[0]/sum[3]) as u8,(sum[1]/sum[3]) as u8,(sum[2]/sum[3]) as u8,(sum[3]/16) as u8]);}
 }}
 out
}
#[cfg(test)]mod tests{use super::*;#[test]fn icon_pixels(){let b=rgba(32);assert_eq!(b.len(),4096);assert_eq!(b[3],0);assert!(b.chunks_exact(4).any(|p|p[0]==255&&p[1]>150&&p[2]<60&&p[3]==255));}}
