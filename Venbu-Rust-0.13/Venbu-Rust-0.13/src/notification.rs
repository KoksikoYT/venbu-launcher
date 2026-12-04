//! Session-only status history. No log files, credentials or background telemetry.
use super::{App,egui};
#[derive(Default)]pub struct History{pub open:bool,entries:std::collections::VecDeque<String>,previous:String}
impl History{
 pub fn len(&self)->usize{self.entries.len()}
 pub fn observe(&mut self,status:&str,busy:bool){if busy||status.is_empty(){return}
  // Only short UI summaries. Do not retain diagnostic reports or multiline raw output.
  let line=status.lines().next().unwrap_or("").chars().take(200).collect::<String>();
  if line.is_empty()||line==self.previous{return}self.previous=line.clone();
  self.entries.push_front(line);self.entries.truncate(40);
 }
}
pub fn show(app:&mut App,ctx:&egui::Context){let mut open=app.notifications.open;if !open{return}
 egui::Window::new(super::tr("Centrum powiadomień")).open(&mut open).default_width(480.).show(ctx,|ui|{
  ui.small("Historia bieżącej sesji, przechowywana wyłącznie w pamięci.");
  if ui.button(super::tr("Wyczyść historię")).clicked(){app.notifications.entries.clear();}
  egui::ScrollArea::vertical().max_height(350.).show(ui,|ui|{for item in &app.notifications.entries{ui.label(item);ui.separator();}});
 });app.notifications.open=open;
}
#[cfg(test)]mod tests{use super::*;#[test]fn dedup_and_bound(){let mut h=History::default();h.observe("running",true);assert_eq!(h.len(),0);h.observe("done\nextra",false);h.observe("done",false);assert_eq!(h.len(),1);for i in 0..60{h.observe(&i.to_string(),false);}assert_eq!(h.len(),40);}}
