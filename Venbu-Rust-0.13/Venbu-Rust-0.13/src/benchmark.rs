//! Local summaries of sampled Core metrics, not continuous per-frame benchmarks.
use std::{fs,io::{Read,Seek,SeekFrom,Write},path::{Path,PathBuf}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX_LOG:u64=8*1024*1024;
const MAX_SAMPLES:usize=2000;
#[derive(Clone,Debug)]pub struct Report{pub current:Vec<(f64,f64)>,pub previous:Vec<(f64,f64)>,pub summary:String}
#[derive(Clone,Copy,Debug)]struct Sample{fps:f64,p95:f64,low:f64,low01:f64,heap:f64,gc:f64,target:f64,level:f64,modules:Option<u8>,stutters:Option<u64>,max_frame:Option<f64>,render_wall:Option<f64>,render_cpu:Option<f64>,cpu_ratio:Option<f64>,profile_samples:Option<f64>,upload_jobs:Option<f64>,upload_deferrals:Option<f64>,upload_ns:Option<f64>}
fn sample(line:&str)->Option<Sample>{
 let (_,fields)=line.split_once("VENBU_METRICS ")?;
 let mut v=[None;18];
 for field in fields.split_ascii_whitespace(){let Some((k,x))=field.split_once('=')else{continue};let(i,max)=match k{"fps"=>(0,100000.),"p95_ms"=>(1,2000.),"low1_fps"=>(2,100000.),"low01_fps"=>(3,100000.),"heap_mib"=>(4,1048576.),"gc_ms"=>(5,3600000.),"target"=>(6,360.),"level"=>(7,2.),"modules"=>(8,15.),"stutters"=>(9,10000000.),"max_frame_ms"=>(10,2000.),"render_wall_ms"=>(11,2000.),"render_cpu_ms"=>(12,2000.),"render_cpu_ratio"=>(13,1.),"profile_samples"=>(14,10000000.),"upload_jobs"=>(15,10000000.),"upload_deferrals"=>(16,10000000.),"upload_ns"=>(17,1e13),_=>continue};
 let n:f64=x.parse().ok()?;if i==13&&n== -1.{continue}if !n.is_finite()||n<0.||n>max||v[i].is_some(){return None}v[i]=Some(n);}
 Some(Sample{fps:v[0]?,p95:v[1]?,low:v[2]?,low01:v[3]?,heap:v[4]?,gc:v[5]?,target:v[6]?,level:v[7]?,modules:v[8].filter(|n|n.fract()==0.).map(|n|n as u8),stutters:v[9].filter(|n|n.fract()==0.).map(|n|n as u64),max_frame:v[10],render_wall:v[11],render_cpu:v[12],cpu_ratio:v[13],profile_samples:v[14],upload_jobs:v[15],upload_deferrals:v[16],upload_ns:v[17]})
}
fn load(path:&Path)->R<Vec<Sample>>{
 let mut f=fs::File::open(path)?;let len=f.metadata()?.len();f.seek(SeekFrom::Start(len.saturating_sub(MAX_LOG)))?;
 let mut b=Vec::new();f.take(MAX_LOG).read_to_end(&mut b)?;
 let text=String::from_utf8_lossy(&b);let mut data=text.lines().rev().filter_map(sample).take(MAX_SAMPLES).collect::<Vec<_>>();data.reverse();
 if data.is_empty(){return Err("Brak pomiarów Core. Uruchom obsługiwaną wersję Fabric i zagraj przed analizą.".into())}Ok(data)
}
fn mean(data:&[Sample],f:impl Fn(&Sample)->f64)->f64{data.iter().map(f).sum::<f64>()/data.len() as f64}
pub fn report(dir:&Path)->Result<Report,String>{
 let data=load(&dir.join("venbu-game.log")).map_err(|e|e.to_string())?;
 let previous=load(&dir.join("venbu-game.previous.log")).unwrap_or_default();
 let summarize=|d:&[Sample]|format!("{} próbek · {:.1} FPS · 1% low {:.1} · p95 {:.2} ms · heap {:.0} MiB · adaptacja {:.0}%",d.len(),mean(d,|s|s.fps),mean(d,|s|s.low),mean(d,|s|s.p95),mean(d,|s|s.heap),100.*mean(d,|s|if s.level>0.{1.}else{0.}));
 let mut summary=format!("Bieżąca sesja: {}",summarize(&data));
 if let Some(max)=data.iter().filter_map(|s|s.max_frame).reduce(f64::max){let stutters:u64=data.iter().filter_map(|s|s.stutters).sum();summary.push_str(&format!("\nSkoki > 2× budżet: {stutters} · najdłuższa klatka: {max:.2} ms (z zachowanych okien)"));}
 if let Some(last)=data.iter().rev().find_map(|s|s.modules){let names=[(1,"cząsteczki"),(2,"cienie"),(4,"chunki"),(8,"encje")].into_iter().filter(|(bit,_)|last&bit!=0).map(|(_,name)|name).collect::<Vec<_>>();summary.push_str(&format!("\nOstatnie aktywne moduły: {}",if names.is_empty(){"brak".into()}else{names.join(", ")}));}
 if data.iter().any(|s|s.upload_jobs.is_some()){let jobs=data.iter().filter_map(|s|s.upload_jobs).sum::<f64>();let deferred=data.iter().filter_map(|s|s.upload_deferrals).sum::<f64>();let ms=data.iter().filter_map(|s|s.upload_ns).sum::<f64>()/1e6;summary.push_str(&format!("\nSmart Chunks: {jobs:.0} uploadów · {deferred:.0} ograniczonych przebiegów · {ms:.0} ms zmierzonej pracy"));}
 let profiled=data.iter().filter(|s|s.profile_samples.unwrap_or(0.)>0.&&s.cpu_ratio.is_some()).collect::<Vec<_>>();
 if !profiled.is_empty(){let ratio=profiled.iter().filter_map(|s|s.cpu_ratio).sum::<f64>()/profiled.len() as f64;let cpu=profiled.iter().filter_map(|s|s.render_cpu).sum::<f64>()/profiled.len() as f64;summary.push_str(&format!("\nRender thread: średnio {cpu:.2} ms CPU, {:.0}% czasu wewnątrz render() na CPU. Pozostały czas może obejmować oczekiwanie; to nie pomiar GPU.",ratio*100.));}
 if data.len()>=20{let n=data.len()/4;let initial=data[..n].iter().map(|s|s.heap).fold(f64::INFINITY,f64::min);let end=data[data.len()-n..].iter().map(|s|s.heap).fold(f64::INFINITY,f64::min);if end-initial>256.&&end>initial*1.25{summary.push_str("\nRosnący minimalny heap w próbkach: możliwy wzrost pamięci roboczej; nie dowodzi wycieku.");}}
 if !previous.is_empty(){let old=mean(&previous,|s|s.fps);let new=mean(&data,|s|s.fps);summary.push_str(&format!("\nPoprzednia sesja: {}",summarize(&previous)));if old>0.{summary.push_str(&format!("\nRóżnica średnich próbek: {:+.1}%",100.*(new/old-1.)));}}
 summary.push_str("\nPorównuj te same ustawienia, trasę i wersję gry; to próbki okien, nie kontrolowany benchmark.");
 let series=|d:&[Sample]|d.iter().map(|s|(s.fps,s.p95)).collect::<Vec<_>>();
 Ok(Report{current:series(&data),previous:series(&previous),summary})
}
pub fn analyze(dir:&Path,report_root:&Path)->R<String>{
 let data=load(&dir.join("venbu-game.log"))?;
 fs::create_dir_all(report_root)?;let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
 let path:PathBuf=report_root.join(format!("venbu-benchmark-{}-{stamp}.csv",std::process::id()));
 let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
 writeln!(out,"sample,fps,p95_ms,low1_fps,low01_fps,heap_mib,gc_ms,target,adaptive_level,modules,stutters,max_frame_ms,render_wall_ms,render_cpu_ms,render_cpu_ratio,profile_samples,upload_jobs,upload_deferrals,upload_ns")?;
 for(i,s)in data.iter().enumerate(){writeln!(out,"{},{:.2},{:.2},{:.2},{:.2},{:.0},{:.0},{:.0},{:.0},{},{},{},{},{},{},{},{},{},{}",i+1,s.fps,s.p95,s.low,s.low01,s.heap,s.gc,s.target,s.level,s.modules.map(|v|v.to_string()).unwrap_or_default(),s.stutters.map(|v|v.to_string()).unwrap_or_default(),s.max_frame.map(|v|format!("{v:.2}")).unwrap_or_default(),s.render_wall.map(|v|format!("{v:.3}")).unwrap_or_default(),s.render_cpu.map(|v|format!("{v:.3}")).unwrap_or_default(),s.cpu_ratio.map(|v|format!("{v:.3}")).unwrap_or_default(),s.profile_samples.map(|v|v.to_string()).unwrap_or_default(),s.upload_jobs.map(|v|v.to_string()).unwrap_or_default(),s.upload_deferrals.map(|v|v.to_string()).unwrap_or_default(),s.upload_ns.map(|v|v.to_string()).unwrap_or_default())?;}
 out.sync_all()?;
 Ok(format!("Próbki: {} | Średnie z okien: {:.1} FPS, 1% low {:.1}, 0.1% low {:.1}, p95 {:.2} ms, heap {:.0} MiB. To średnie okresowych pomiarów, nie globalne percentyle. CSV: {}",data.len(),mean(&data,|s|s.fps),mean(&data,|s|s.low),mean(&data,|s|s.low01),mean(&data,|s|s.p95),mean(&data,|s|s.heap),path.display()))
}
#[cfg(test)]mod tests{use super::*;const LINE:&str="VENBU_METRICS fps=180.0 p95_ms=6.0 low1_fps=160.0 low01_fps=140.0 heap_mib=2048 gc_ms=20 memory_pressure=false gc_pressure=0 target=180 level=0";#[test]fn parses_only_finite_metrics(){let s=sample(LINE).unwrap();assert_eq!(s.fps,180.);assert_eq!(s.heap,2048.);assert!(sample(&LINE.replace("fps=180.0","fps=NaN")).is_none());assert!(sample("random game log").is_none());assert!(sample(&LINE.replace("target=180","target=9999")).is_none());}#[test]fn average(){let a=sample(LINE).unwrap();let b=Sample{fps:120.,..a};assert_eq!(mean(&[a,b],|s|s.fps),150.);}}

#[cfg(test)]mod extended_tests{use super::*;#[test]fn extended_and_legacy(){let line="VENBU_METRICS fps=180 p95_ms=6 low1_fps=160 low01_fps=140 heap_mib=2048 gc_ms=20 target=180 level=0";assert!(sample(line).unwrap().modules.is_none());let s=sample(&format!("{line} modules=5 stutters=8 max_frame_ms=40 render_wall_ms=3.1")).unwrap();assert_eq!(s.modules,Some(5));assert_eq!(s.stutters,Some(8));assert_eq!(s.max_frame,Some(40.));assert_eq!(s.render_wall,Some(3.1));assert!(sample(&format!("{line} modules=16")).is_none());}}

#[cfg(test)]mod v2_tests{use super::*;#[test]fn parses_unknown_cpu_and_upload_metrics(){let line="VENBU_METRICS fps=180 p95_ms=6 low1_fps=160 low01_fps=140 heap_mib=2048 gc_ms=20 target=180 level=0 render_cpu_ratio=-1 upload_jobs=10 upload_deferrals=2 upload_ns=400000";let s=sample(line).unwrap();assert_eq!(s.cpu_ratio,None);assert_eq!(s.upload_jobs,Some(10.));}}
