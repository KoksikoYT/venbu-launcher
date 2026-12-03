#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
mod migration;
mod performance;
mod updater;
mod diagnostics;
mod instances;
mod benchmark;
mod settings;
mod distribution;
mod singleton;
mod selftest;
mod branding;
mod mod_library;
mod mod_sets;
mod ui_shell;
mod i18n;
mod account_vault;
mod extras;
mod guardian;
mod presence;
use i18n::tr;
use eframe::egui;
use serde::{Serialize,Deserialize};
use std::{path::{Path,PathBuf},process::Command,sync::mpsc};
// OAuth public application identifier, never a client secret.
const DEFAULT_CLIENT_ID:&str="2f41395c-123b-40c7-bdac-893059b5b223";
#[derive(Serialize,Deserialize,Clone)]
#[serde(default)]
struct Config { discord_rpc:bool, discord_app_id:String, isolate_versions:bool, remember_accounts:bool, ui_zoom:f32, onboarding_done:bool, language:i18n::Language, selected_folder:Option<PathBuf>, instances:std::collections::BTreeMap<String,PathBuf>, known_folders:Vec<PathBuf>, folder_names:std::collections::BTreeMap<PathBuf,String>, forgotten_folders:Vec<PathBuf>, mc:String, fabric:bool, quilt:bool, forge:bool, neo:bool, ram:u32, smart_ram:bool, zgc:bool, profile:usize, close:bool, instance:PathBuf, command:PathBuf, client_id:String, auto_prepare_updates:bool, apply_profile_on_launch:bool, core:performance::CoreSettings }
impl Default for Config { fn default()->Self { Self{discord_rpc:false,discord_app_id:option_env!("VENBU_DISCORD_CLIENT_ID").unwrap_or("").into(),isolate_versions:false,remember_accounts:false,ui_zoom:1.0,onboarding_done:false,language:i18n::Language::default(),selected_folder:None,instances:Default::default(),known_folders:Vec::new(),folder_names:Default::default(),forgotten_folders:Vec::new(),mc:"1.21.4".into(),fabric:true,quilt:false,forge:false,neo:false,ram:4,smart_ram:true,zgc:false,profile:0,close:true,instance:base().join("instance"),command:PathBuf::new(),client_id:DEFAULT_CLIENT_ID.into(),auto_prepare_updates:false,apply_profile_on_launch:false,core:Default::default()} } }
impl Config {
 fn normalize(&mut self){self.ui_zoom=if self.ui_zoom.is_finite(){self.ui_zoom.clamp(0.85,1.3)}else{1.0};if self.client_id.trim().is_empty(){self.client_id=DEFAULT_CLIENT_ID.into();}self.ram=self.ram.clamp(2,16);self.profile=self.profile.min(3);self.core.modules&=15;if [self.fabric,self.quilt,self.forge,self.neo].into_iter().filter(|v|*v).count()>1{self.fabric=false;self.quilt=false;self.forge=false;self.neo=false;}if self.mc.is_empty()||self.mc.len()>80||!self.mc.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'|b'+')){self.mc="1.21.4".into();}}
 fn key(&self)->String {format!("{}-{}",if self.neo{"neoforge"}else if self.forge{"forge"}else if self.quilt{"quilt"}else if self.fabric{"fabric"}else{"vanilla"},self.mc.replace(|c:char|!c.is_ascii_alphanumeric()&&c!='.'&&c!='-',"_"))}
 fn active(&self)->PathBuf {if !self.isolate_versions{if let Some(p)=&self.selected_folder{return p.clone()}}self.instances.get(&self.key()).cloned().unwrap_or_else(||if self.mc=="1.21.4"&&self.fabric{self.instance.clone()}else{base().join("instances").join(self.key())})}
 fn folder_key(p:&Path)->PathBuf {p.canonicalize().unwrap_or_else(|_|p.to_path_buf())}
 fn same_folder(a:&Path,b:&Path)->bool {a==b||Self::folder_key(a)==Self::folder_key(b)}
 fn label(&self,p:&Path)->String {
  self.folder_names.get(p).cloned()
   .unwrap_or_else(||p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned())
 }
 fn remember_path(&mut self,p:PathBuf){
  if !self.known_folders.iter().any(|q|Self::same_folder(q,&p)){self.known_folders.push(p);}
 }
 fn set_active(&mut self,p:PathBuf){
  let p=Self::folder_key(&p);
  let key=self.key();
  if let Some(old)=self.instances.get(&key).cloned(){self.remember_path(Self::folder_key(&old));}
  self.forgotten_folders.retain(|q|!Self::same_folder(q,&p));
  self.remember_path(p.clone());
  self.instances.insert(key,p.clone());self.selected_folder=if self.isolate_versions{None}else{Some(p)};
 }
 fn select_default(&mut self){
  if let Some(p)=self.selected_folder.take(){self.remember_path(Self::folder_key(&p));}
  let key=self.key();
  if let Some(p)=self.instances.remove(&key){self.remember_path(Self::folder_key(&p));}
 }
 fn rename_folder(&mut self,p:&Path,name:&str)->Result<(),String>{
  let name=name.trim();
  if name.is_empty()||name.chars().count()>80||name.chars().any(char::is_control){return Err("Nazwa musi mieć od 1 do 80 znaków bez znaków sterujących.".into())}
  let p=Self::folder_key(p);
  self.folder_names.retain(|q,_|!Self::same_folder(q,&p));
  self.folder_names.insert(p,name.to_owned());Ok(())
 }
 fn forget_folder(&mut self,p:&Path){
  let p=Self::folder_key(p);
  self.instances.retain(|_,q|!Self::same_folder(q,&p));
  self.known_folders.retain(|q|!Self::same_folder(q,&p));
  self.folder_names.retain(|q,_|!Self::same_folder(q,&p));
  if self.selected_folder.as_ref().is_some_and(|q|Self::same_folder(q,&p)){self.selected_folder=None;}
  if !self.forgotten_folders.iter().any(|q|Self::same_folder(q,&p)){self.forgotten_folders.push(p);}
 }
 fn remembered_at(&self,imports:&Path)->Vec<PathBuf>{
  let mut paths=self.instances.values().cloned().collect::<Vec<_>>();
  paths.extend(self.known_folders.iter().cloned());paths.extend(self.selected_folder.iter().cloned());
  paths.extend(migration::previous_imports(imports));
  let hidden=self.forgotten_folders.iter().map(|p|Self::folder_key(p)).collect::<std::collections::HashSet<_>>();
  let mut seen=std::collections::HashSet::new();
  let mut rows=paths.into_iter().map(|p|Self::folder_key(&p)).filter(|p|!hidden.contains(p)&&seen.insert(p.clone())).map(|p|(self.label(&p).to_lowercase(),p)).collect::<Vec<_>>();
  rows.sort();rows.into_iter().map(|(_,p)|p).collect()
 }
 fn remembered(&self)->Vec<PathBuf>{self.remembered_at(&base().join("imports"))}
}
fn base()->PathBuf { std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Venbu") }
enum Event { Benchmark(Result<benchmark::Report,String>,PathBuf), Status(String), ModSearch(Result<Vec<engine::ModSearchHit>,String>,String), DeviceCode(engine::DeviceLogin), Login(engine::Account), Done(Result<String,String>,bool), Installed(Result<PathBuf,String>), Restart(Result<updater::Update,String>) }
struct App { presence:presence::Controller, update_ack:Option<(String,std::time::Instant)>, accounts:Vec<engine::Account>, browser_open:bool, browser_query:String, browser_results:Vec<engine::ModSearchHit>, browser_icons:std::collections::BTreeMap<String,egui::TextureHandle>, browser_context:String, browser_offset:usize, browser_page:usize, detected_imports:Vec<(String,PathBuf)>, login_cancel:Option<std::sync::Arc<std::sync::atomic::AtomicBool>>, login_device:Option<engine::DeviceLogin>, perf_report:Option<(PathBuf,benchmark::Report)>, mod_view:Option<std::sync::Arc<mod_library::LibraryView>>, mod_context:Option<PathBuf>, folder_cache:Option<(std::time::Instant,Vec<PathBuf>)>, folder_edit:Option<(PathBuf,String)>, folder_remove:Option<PathBuf>, settings_error:Option<String>, status_open:bool, mod_error:Option<String>, mod_sets:Vec<PathBuf>, mod_search:String, mod_filter:usize, mod_page:usize, mod_folder:Option<String>, mod_folder_page:usize, mod_scan:Option<(PathBuf,mpsc::Receiver<Result<(Vec<mod_library::ModFile>,Vec<PathBuf>,Option<String>),String>>)>, mod_cache:Option<(PathBuf,std::time::Instant,std::sync::Arc<Vec<mod_library::ModFile>>)>, logo:egui::TextureHandle, versions:Vec<(String,String)>, catalog_rx:Option<mpsc::Receiver<Result<Vec<(String,String)>,String>>>, version_query:String, snapshots:bool, account:Option<engine::Account>, work:Option<mpsc::Receiver<Event>>, cfg:Config, tab:usize, status:String, pending_update:Option<updater::Update>, installed_update:Option<PathBuf>, update_check_rx:Option<mpsc::Receiver<Result<Option<updater::Update>,String>>>, update_notice:String, update_auto_pending:bool, update_busy:bool, rx:Option<mpsc::Receiver<Result<(usize,PathBuf),String>>>, import_key:Option<String> }
impl App {fn refresh_catalog(&mut self){if self.catalog_rx.is_some(){return}let(tx,rx)=mpsc::channel();self.catalog_rx=Some(rx);std::thread::spawn(move||{let _=tx.send(engine::versions().map_err(|e|e.to_string()));});}fn update_idle(&self)->bool{self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&self.update_check_rx.is_none()}
 fn prepare_update(&mut self,version:updater::Update){
  if !self.update_idle(){return}
  let(tx,rx)=mpsc::channel();self.work=Some(rx);self.update_busy=true;self.update_auto_pending=false;self.status="Pobieranie i przygotowywanie aktualizacji…".into();
  std::thread::spawn(move||{let r=updater::install_side_by_side(&version,&base().join("updates"),&base().join("launcher-versions")).map_err(|e|e.to_string());let _=tx.send(Event::Installed(r));});
 }
 fn apply_update(&mut self,version:updater::Update){
  if !self.update_idle(){return}
  let prepared=self.installed_update.is_some();
  let(tx,rx)=mpsc::channel();self.work=Some(rx);self.update_busy=true;self.update_auto_pending=false;self.status="Pobieranie, weryfikacja i uruchamianie aktualizacji…".into();
  std::thread::spawn(move||{
   let downloads=base().join("updates");let versions=base().join("launcher-versions");
   let result=(||->Result<updater::Update,String>{if !prepared{updater::install_side_by_side(&version,&downloads,&versions).map_err(|e|e.to_string())?;}let path=updater::reverify_prepared(&version,&downloads,&versions).map_err(|e|e.to_string())?;updater::self_test_prepared(&path).map_err(|e|e.to_string())?;updater::reverify_prepared(&version,&downloads,&versions).map_err(|e|e.to_string())?;Ok(version)})();
   let _=tx.send(Event::Restart(result));
  });
 }
 fn check_updates(&mut self,ctx:&egui::Context){
  if distribution::store_managed(){self.update_notice="Aktualizacje tej instalacji obsługuje Microsoft Store.".into();return}
  if self.update_check_rx.is_some()||self.update_busy{return}
  let(tx,rx)=mpsc::channel();self.update_check_rx=Some(rx);self.update_notice="Sprawdzanie aktualizacji Venbu…".into();let ctx=ctx.clone();
  std::thread::spawn(move||{let _=tx.send(updater::check().map_err(|e|e.to_string()));ctx.request_repaint();});
 }
 fn poll_updates(&mut self,ctx:&egui::Context){
  let result=self.update_check_rx.as_ref().and_then(|rx|match rx.try_recv(){Ok(r)=>Some(r),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Przerwano sprawdzanie aktualizacji".into())),Err(_)=>None});
  if let Some(result)=result{
   self.update_check_rx=None;
   match result{
    Ok(Some(version))=>{
     if self.pending_update.as_ref()!=Some(&version){self.installed_update=None;}
     self.update_notice=format!("Dostępna aktualizacja {}",version.tag);
     self.pending_update=Some(version);
     self.update_auto_pending=self.cfg.auto_prepare_updates&&self.installed_update.is_none();
    },
    Ok(None)=>{self.pending_update=None;self.installed_update=None;self.update_auto_pending=false;self.update_notice="Brak nowszego wydania Venbu.".into();},
    Err(e)=>{self.update_notice=e;self.update_auto_pending=false;}
   }
  }
  if self.update_auto_pending&&self.cfg.auto_prepare_updates&&self.update_idle(){if let Some(version)=self.pending_update.clone(){self.prepare_update(version);}else{self.update_auto_pending=false;}}
  if self.update_check_rx.is_some(){ctx.request_repaint_after(std::time::Duration::from_secs(1));}
 }
 fn update_banner(&mut self,ctx:&egui::Context){
  let Some(version)=self.pending_update.clone()else{return};
  if distribution::store_managed(){return}
  egui::TopBottomPanel::top("update_banner").frame(egui::Frame::new().fill(egui::Color32::from_rgb(35,30,15)).inner_margin(12)).show(ctx,|ui|{
   ui.horizontal_wrapped(|ui|{
    ui.label(egui::RichText::new(format!("{}: Venbu {}",tr("Dostępna aktualizacja"),version.tag)).strong().color(ui_shell::GOLD));
    if self.update_busy{ui.spinner();ui.label(tr("Aktualizowanie…"));}
    else if ui.add_enabled(self.update_idle(),egui::Button::new(egui::RichText::new(if self.installed_update.is_some(){tr("Uruchom nową wersję")}else{tr("Zaktualizuj i uruchom ponownie")}).strong().color(egui::Color32::from_rgb(14,14,12))).fill(ui_shell::GOLD)).clicked(){self.apply_update(version);}
    if ui.small_button(tr("Szczegóły")).clicked(){self.tab=4;}
   });
  });
 }

    fn save(&mut self) {
        self.settings_error = settings::save(&base(), &self.cfg)
            .err()
            .map(|error| format!("Nie udało się zapisać ustawień. {error}"));
    }
}
impl eframe::App for App {fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){i18n::set(self.cfg.language);self.presence.sync(self.cfg.discord_rpc,&self.cfg.discord_app_id);if let Some((id,since))=&self.update_ack{if since.elapsed()>=std::time::Duration::from_secs(2){if updater::acknowledge(id).is_ok(){self.update_ack=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(500));}}else{ctx.request_repaint_after(std::time::Duration::from_millis(200));}}if let Some(rx)=&self.work { match rx.try_recv(){ Ok(Event::Benchmark(result,path))=>{self.work=None;match result{Ok(report)=>{self.perf_report=Some((path,report));self.status="Analiza wydajności gotowa".into();},Err(e)=>{self.perf_report=None;self.status=e;}}}, Ok(Event::ModSearch(result,key))=>{self.work=None;if key==self.cfg.key(){match result{Ok(hits)=>{self.browser_icons.clear();for hit in &hits{if let Some(rgba)=&hit.icon_rgba{if rgba.len()==48*48*4{let texture=ctx.load_texture(format!("mod-icon-{}",hit.project),egui::ColorImage::from_rgba_unmultiplied([48,48],rgba),egui::TextureOptions::LINEAR);self.browser_icons.insert(hit.project.clone(),texture);}}}self.browser_results=hits;self.browser_page=0;self.browser_context=key;self.status="Modrinth search complete".into();},Err(e)=>self.status=e}}},Ok(Event::Status(s))=>{self.status=s;if self.login_cancel.is_some(){self.login_device=None;}},Ok(Event::DeviceCode(d))=>{if self.login_cancel.as_ref().is_some_and(|c|!c.load(std::sync::atomic::Ordering::Relaxed)){ctx.open_url(egui::OpenUrl::new_tab(d.url.clone()));self.login_device=Some(d);self.status="Kontynuuj logowanie w przeglądarce".into();}}, Ok(Event::Restart(r))=>{self.work=None;self.update_busy=false;match r{Ok(version)=>{self.save();if self.settings_error.is_none(){match updater::start_supervisor(&version){Ok(())=>ctx.send_viewport_cmd(egui::ViewportCommand::Close),Err(e)=>self.status=e.to_string()}}},Err(e)=>self.status=e}},Ok(Event::Installed(r))=>{self.work=None;self.update_busy=false;self.status=match r{Ok(p)=>{self.installed_update=Some(p.clone());format!("Aktualizacja przygotowana: {}",p.display())},Err(e)=>e};}, Ok(Event::Login(a))=>{let cancelled=self.login_cancel.take().is_some_and(|c|c.load(std::sync::atomic::Ordering::Relaxed));self.login_device=None;if !cancelled{self.status=format!("{}: {}",tr("Zalogowano"),a.name);self.accounts.retain(|old|old.uuid!=a.uuid&&!old.expired());self.accounts.insert(0,a.clone());self.accounts.truncate(8);self.account=Some(a);self.persist_accounts();}else{self.status="Logowanie anulowane".into();}self.work=None;}, Ok(Event::Done(r,launch))=>{self.login_cancel=None;self.login_device=None;self.mod_view=None;self.mod_sets.clear();self.mod_cache=None;self.mod_scan=None;self.mod_error=None;let ok=r.is_ok();self.status=r.unwrap_or_else(|e|e);self.work=None;if ok&&launch&&self.cfg.close&&self.settings_error.is_none(){ctx.send_viewport_cmd(egui::ViewportCommand::Close);}},Err(mpsc::TryRecvError::Disconnected)=>{self.work=None;self.login_cancel=None;self.login_device=None;self.update_busy=false;self.status="Przerwano operację".into();},Err(_)=>ctx.request_repaint_after(std::time::Duration::from_millis(150))} }
if let Some(rx)=&self.catalog_rx{match rx.try_recv(){Ok(r)=>{self.catalog_rx=None;match r{Ok(v)=>{self.versions=v;},Err(e)=>{if self.work.is_none(){self.status=format!("Katalog wersji: {e}. Dostępna jest lista wbudowana.");}}}},Err(mpsc::TryRecvError::Disconnected)=>{self.catalog_rx=None;},Err(_)=>ctx.request_repaint_after(std::time::Duration::from_millis(200))}}
if let Some(rx)=&self.rx {match rx.try_recv(){Ok(r)=>{self.rx=None;let key=self.import_key.take();self.status=match r{Ok((n,p))=>{self.cfg.apply_profile_on_launch=false;self.cfg.set_active(p.clone());if let Some(k)=key{if let Some(old)=self.cfg.instances.insert(k,p){self.cfg.remember_path(Config::folder_key(&old));}}self.folder_cache=None;self.save();self.mod_view=None;self.mod_sets.clear();self.mod_cache=None;self.mod_scan=None;self.mod_error=None;self.mod_search.clear();self.mod_filter=0;self.mod_page=0;self.tab=1;format!("Zaimportowano {n} plików. Zachowano ustawienia grafiki. Raport: venbu-import-report.txt. Sprawdź wersję i modloader instancji.")},Err(e)=>e};},Err(mpsc::TryRecvError::Disconnected)=>{self.rx=None;self.import_key=None;self.status="Przerwano import".into();},Err(_)=>ctx.request_repaint_after(std::time::Duration::from_millis(200))}}
 if self.work.is_none(){let old=self.accounts.len();self.accounts.retain(|a|!a.expired());if old!=self.accounts.len(){self.persist_accounts();}if self.account.as_ref().is_some_and(|a|a.expired()){self.account=None;self.status="Sesja wygasła. Zaloguj się ponownie.".into();}}
 if self.work.is_some()||self.rx.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(150));}
 let finished=self.mod_scan.as_ref().and_then(|(p,rx)|match rx.try_recv(){Ok(r)=>Some((p.clone(),r)),Err(mpsc::TryRecvError::Disconnected)=>Some((p.clone(),Err("Przerwano odczyt modów".into()))),Err(_)=>None});
 if let Some((path,result))=finished{self.mod_scan=None;self.mod_view=None;match result{Ok((rows,sets,note))=>{self.mod_error=None;self.mod_sets=sets;if let Some(s)=note{self.status=s;}self.mod_cache=Some((path,std::time::Instant::now(),std::sync::Arc::new(rows)));},Err(e)=>{self.status=e.clone();self.mod_error=Some(e);self.mod_cache=None;}}}

 if self.mod_scan.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(150));}
 self.poll_updates(ctx);
 self.onboarding(ctx);
 self.update_banner(ctx);
 ui_shell::navigation(self,ctx);
 ui_shell::login_panel(self,ctx);
 ui_shell::status(self,ctx);
 egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(17,18,20)).inner_margin(22)).show(ctx,|ui|{
 let tab=self.tab;
 let mut page=|ui:&mut egui::Ui|{
 ui_shell::page_header(ui,self.tab);
 match self.tab {0=>{ui_shell::hero(ui,&self.logo,&self.cfg.mc); self.folder_picker(ui);
 ui.add_space(12.);
 let before=self.cfg.key();let before_profile=self.cfg.profile;
 ui.columns(2,|cols|{
 ui_shell::panel(&mut cols[0],|ui|{ui.heading(tr("Wersja gry"));ui.add_enabled_ui(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),|ui|{ui.label(tr("Modloader"));centered_control(ui,|ui|{egui::ComboBox::from_id_salt("Modloader").width(240.).selected_text(if self.cfg.neo{"NeoForge"}else if self.cfg.forge{"Forge"}else if self.cfg.quilt{"Quilt"}else if self.cfg.fabric{"Fabric"}else{"Vanilla"}).show_ui(ui,|ui|{for (name,f,q,g,n) in [("Vanilla",false,false,false,false),("Fabric",true,false,false,false),("Quilt",false,true,false,false),("Forge",false,false,true,false),("NeoForge",false,false,false,true)]{if ui.selectable_label(self.cfg.fabric==f && self.cfg.quilt==q && self.cfg.forge==g && self.cfg.neo==n,name).clicked(){self.cfg.fabric=f;self.cfg.quilt=q;self.cfg.forge=g;self.cfg.neo=n;}}});});ui.checkbox(&mut self.snapshots,tr("Pokaż wersje starsze i testowe"));if ui.add_enabled(self.catalog_rx.is_none(),egui::Button::new(tr("Odśwież wersje")).min_size(egui::vec2(240.,34.))).clicked(){self.refresh_catalog();}if self.catalog_rx.is_some(){ui.spinner();}ui.add_sized([240.,32.],egui::TextEdit::singleline(&mut self.version_query).hint_text(tr("Szukaj wersji…")));ui.label(tr("Wersja"));centered_control(ui,|ui|{egui::ComboBox::from_id_salt("Wersja").width(240.).selected_text(&self.cfg.mc).show_ui(ui,|ui|{for (id,kind) in &self.versions{if (kind=="release"||self.snapshots)&&id.to_ascii_lowercase().contains(&self.version_query.to_ascii_lowercase()){ui.selectable_value(&mut self.cfg.mc,id.clone(),id);}}});});});});
 ui_shell::panel(&mut cols[1],|ui|{ui.heading(tr("Twoje konto"));ui.label(egui::RichText::new(self.account.as_ref().map(|a|a.name.as_str()).unwrap_or(tr("Nie zalogowano"))).strong().color(if self.account.is_some(){egui::Color32::from_rgb(143,216,179)}else{egui::Color32::from_rgb(180,180,174)}));if ui.add_enabled(self.account.is_some()&&self.work.is_none(),egui::Button::new(tr("Wyloguj")).min_size(egui::vec2(240.,30.))).clicked(){if let Some(a)=self.account.take(){self.accounts.retain(|old|old.uuid!=a.uuid);}self.persist_accounts();self.status="Wylogowano z Venbu".into();}
if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&!self.cfg.client_id.trim().is_empty(),egui::Button::new(if self.account.is_some(){tr("Dodaj konto Microsoft")}else{tr("Zaloguj Microsoft")}).min_size(egui::vec2(260.,42.))).clicked(){let id=self.cfg.client_id.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);let cancel=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));self.login_cancel=Some(cancel.clone());self.status="Przygotowywanie logowania Microsoft…".into();let ctx=ctx.clone();std::thread::spawn(move||{match engine::login(&id,|s|{let _=tx.send(Event::Status(s));ctx.request_repaint();},|d|{let _=tx.send(Event::DeviceCode(d));ctx.request_repaint();},&cancel){Ok(a)=>{let _=tx.send(Event::Login(a));},Err(e)=>{let _=tx.send(Event::Done(Err(e.to_string()),false));}}ctx.request_repaint();});}
if !self.accounts.is_empty(){ui.menu_button(tr("Konta"),|ui|{for account in self.accounts.clone().into_iter().filter(|a|!a.expired()){if ui.add_enabled(self.work.is_none(),egui::Button::new(&account.name)).clicked(){self.account=Some(account);}}});}
ui.add_space(8.);ui.separator();ui.heading(tr("Wydajność"));centered_control(ui,|ui|{egui::ComboBox::from_id_salt("Profil").width(240.).selected_text([tr("Najwięcej FPS"),tr("Rywalizacja"),tr("Zbalansowany"),tr("Własny")][self.cfg.profile.min(3)]).show_ui(ui,|ui|{for(i,t)in [tr("Najwięcej FPS"),tr("Rywalizacja"),tr("Zbalansowany"),tr("Własny")].iter().enumerate(){ui.selectable_value(&mut self.cfg.profile,i,*t);}});});ui.label(if self.cfg.smart_ram{tr("RAM: automatycznie").into()}else{format!("RAM: {} GB",self.cfg.ram)});
});
 });
 if before!=self.cfg.key()||before_profile!=self.cfg.profile{self.reset_mods();self.save();}
 ui.add_space(8.);if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&self.account.is_some(),egui::Button::new(egui::RichText::new(tr("GRAJ")).size(20.).strong().color(if self.account.is_some(){egui::Color32::from_rgb(12,12,10)}else{egui::Color32::from_rgb(172,172,166)})).min_size(egui::vec2(ui.available_width(),58.)).fill(if self.account.is_some(){egui::Color32::from_rgb(255,204,0)}else{egui::Color32::from_rgb(46,46,43)})).clicked(){self.save();let mut cfg=self.cfg.clone();cfg.instance=cfg.active();let a=self.account.clone().unwrap();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Pobieranie i weryfikacja plików gry…".into();std::thread::spawn(move||{let mut stage=String::from("Przygotowanie");let r=engine::launch(&base().join("runtime"),&cfg.instance,cfg.ram,cfg.smart_ram,cfg.zgc,cfg.profile,cfg.apply_profile_on_launch,cfg.core,Some(&a),&cfg.mc,cfg.fabric,cfg.quilt,cfg.forge,cfg.neo,|s|{stage=s.to_owned();let _=tx.send(Event::Status(stage.clone()));}).map(|_|"Uruchomiono proces gry".into()).map_err(|e|format!("{stage}: {e}"));let _=tx.send(Event::Done(r,true));});}

 if self.account.is_none(){ui.label(egui::RichText::new(tr("Zaloguj się do Microsoft, aby zagrać.")).color(ui_shell::MUTED));}
 ui.add_space(8.);ui.horizontal_wrapped(|ui|{if ui.add_enabled(self.rx.is_none()&&self.work.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Importuj z launchera")).min_size(egui::vec2(220.,36.))).clicked(){if let Some(src)=rfd::FileDialog::new().pick_folder(){let dst=base().join("imports");let(tx,rx)=mpsc::channel();self.rx=Some(rx);self.import_key=Some(self.cfg.key());self.status="Importowanie danych gry…".into();std::thread::spawn(move||{let _=tx.send(migration::import(&src,&dst));});}} if ui.add(egui::Button::new(tr("Otwórz folder gry")).min_size(egui::vec2(220.,34.))).clicked(){self.status=ui_shell::open_folder(&self.cfg.active()).unwrap_or_else(|e|e);}});
 },1=>{
 ui.horizontal(|ui|{ui.label(egui::RichText::new(self.cfg.label(&self.cfg.active())).strong().size(16.));ui.menu_button(tr("Zmień instancję"),|ui|self.folder_picker(ui));});
 let active_dir=self.cfg.active();
 let loader=if self.cfg.neo{"neoforge"}else if self.cfg.forge{"forge"}else if self.cfg.quilt{"quilt"}else if self.cfg.fabric{"fabric"}else{"vanilla"};
 if self.mod_context.as_ref()!=Some(&active_dir){self.reset_mods();self.mod_context=Some(active_dir.clone());}
 if self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&self.mod_error.is_none()&&self.mod_cache.as_ref().is_none_or(|(p,t,_)|p!=&active_dir||t.elapsed().as_secs()>=6){
 let path=active_dir.clone();let previous=self.mod_cache.as_ref().filter(|(p,_,_)|p==&path).map(|(_,_,rows)|rows.clone());let(tx,rx)=mpsc::channel();self.mod_scan=Some((path.clone(),rx));std::thread::spawn(move||{
 let result=(||->Result<(Vec<mod_library::ModFile>,Vec<PathBuf>,Option<String>),String>{
 let rows=mod_library::scan_all_cached(&path,previous.as_deref().map(Vec::as_slice).unwrap_or(&[])).map_err(|e|e.to_string())?;let sets=mod_sets::folders_from_rows(&path,&rows);Ok((rows,sets,None))
 })();let _=tx.send(result);
 });
 }
 if self.mod_scan.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(150));}
 if self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&self.mod_error.is_none(){if let Some((p,t,_))=&self.mod_cache{if p==&active_dir{ctx.request_repaint_after(std::time::Duration::from_secs(6).saturating_sub(t.elapsed()));}}}
 let rows=self.mod_cache.as_ref().filter(|(p,_,_)|p==&active_dir).map(|(_,_,rows)|rows.clone()).unwrap_or_else(||{static EMPTY:std::sync::OnceLock<std::sync::Arc<Vec<mod_library::ModFile>>>=std::sync::OnceLock::new();EMPTY.get_or_init(Default::default).clone()});
 let view=self.library_view(&rows,&active_dir);
 if self.browser_open{self.modrinth_browser(ui,ctx,loader);return;}
 if self.mod_folder.is_none(){
  ui.label(egui::RichText::new(tr("Wybierz folder wersji Minecrafta")).size(17.).strong());
  ui.add_space(8.);
  if self.mod_scan.is_some(){ui.spinner();}
  let groups=&view.groups;
  let cols=if ui.available_width()>=780.{3}else{2};
  let per=(((ui.available_height()-64.).max(82.)/82.).floor() as usize).clamp(1,12)*cols;
  let pages=groups.len().div_ceil(per).max(1);self.mod_folder_page=self.mod_folder_page.min(pages-1);
  ui.horizontal(|ui|{if ui.add_enabled(self.mod_folder_page>0,egui::Button::new("←")).clicked(){self.mod_folder_page-=1;}ui.label(format!("{} / {}",self.mod_folder_page+1,pages));if ui.add_enabled(self.mod_folder_page+1<pages,egui::Button::new("→")).clicked(){self.mod_folder_page+=1;}});
  let first=self.mod_folder_page*per;let end=(first+per).min(groups.len());
  let width=(ui.available_width()-ui.spacing().item_spacing.x*(cols-1) as f32)/cols as f32;
  for start in (first..end).step_by(cols){ui.horizontal(|ui|{for (version,count) in &groups[start..(start+cols).min(end)]{
   let active=version==&self.cfg.mc;
   let label=egui::RichText::new(format!("▰  {}\n{count} {}{}",tr(version),tr("modów"),if active{format!(" · {}",tr("aktualna"))}else{String::new()})).size(16.).strong().color(if active{ui_shell::GOLD}else{egui::Color32::from_rgb(230,232,236)});
   if ui.add_sized([width,70.],egui::Button::new(label).fill(egui::Color32::from_rgb(27,29,33))).clicked(){self.mod_folder=Some(version.clone());self.mod_page=0;self.mod_search.clear();self.mod_filter=0;}
  }});}
  if let Some(error)=&self.mod_error{ui.colored_label(ui_shell::GOLD,error);}
  return;
 }
 let browsing=self.mod_folder.clone().unwrap_or_else(||self.cfg.mc.clone());
 let active_version=browsing==self.cfg.mc;
 ui.horizontal(|ui|{
  if ui.add_sized([44.,36.],egui::Button::new(egui::RichText::new("←").size(22.))).on_hover_text(tr("Powrót do folderów wersji")).clicked(){self.mod_folder=None;self.mod_folder_page=0;self.mod_page=0;return;}
  ui.label(egui::RichText::new(format!("{} / {}",tr("Mody"),tr(&browsing))).size(20.).strong());
  if active_version{ui.colored_label(ui_shell::GOLD,tr("Aktualna wersja"));}
 });
 if self.mod_folder.is_none(){return;}
  ui.horizontal_wrapped(|ui|{
 if active_version{ui.label(egui::RichText::new(loader).strong());}else{ui.label(egui::RichText::new(tr("Podgląd biblioteki")).color(ui_shell::MUTED));}
 let (on,off)=(view.on,view.off);ui.label(egui::RichText::new(format!("{} {} · {} ON · {} OFF",view.groups.iter().find(|(v,_)|v==&browsing).map(|(_,n)|*n).unwrap_or(0),tr("modów"),on,off)).color(ui_shell::MUTED));
 if self.mod_scan.is_some(){ui.spinner();}
 });
 let matching_sets=self.mod_sets.iter().filter(|p|mod_sets::matches_version(p,&active_dir.join("mods"),&browsing)).count();
 if active_version&&matching_sets>0{ui.menu_button(format!("{} ({matching_sets})",tr("Zestawy")),|ui|{
 ui.colored_label(ui_shell::GOLD,tr("Wykryto zestawy modów w podfolderach."));
 ui.label(tr("Aktywuj zestaw zgodny z wersją gry. Pozostałe pozostaną widoczne w bibliotece jako archiwum."));
 let owned=mod_sets::owned_import(&active_dir,&base().join("imports"));
 if !owned{ui.label(tr("Aby aktywować zestaw, najpierw użyj importu z innego launchera."));}
 egui::ScrollArea::vertical().max_height(240.).show(ui,|ui|{for choice in self.mod_sets.clone().into_iter().filter(|p|mod_sets::matches_version(p,&active_dir.join("mods"),&browsing)){let label=choice.strip_prefix(active_dir.join("mods")).unwrap_or(&choice).display().to_string();if ui.add_enabled(owned&&self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(format!("{}: {label}",tr("Aktywuj")))).clicked(){let dir=active_dir.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Przenoszenie zestawu do aktywnych modów…".into();std::thread::spawn(move||{let r=mod_sets::activate(&dir,&choice,&base().join("imports")).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}}});
 });}
 ui.add_space(8.);
 ui.horizontal_wrapped(|ui|{
 if ui.add_enabled(active_version&&loader!="vanilla",egui::Button::new(tr("Przeglądaj Modrinth"))).clicked(){self.browser_open=true;self.browser_context.clear();self.browser_results.clear();self.browser_icons.clear();self.browser_offset=0;self.browser_page=0;}
 if ui.add_enabled(active_version&&(self.cfg.fabric||self.cfg.quilt||self.cfg.forge||self.cfg.neo)&&self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&self.mod_cache.is_some(),egui::Button::new(egui::RichText::new(tr("Zainstaluj paczkę FPS")).strong().color(egui::Color32::from_rgb(12,12,10))).fill(ui_shell::GOLD).min_size(egui::vec2(210.,42.))).clicked(){let mc=self.cfg.mc.clone();let loader=if self.cfg.neo{"neoforge"}else if self.cfg.forge{"forge"}else if self.cfg.quilt{"quilt"}else{"fabric"};let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Sprawdzanie obecnych modów i doinstalowywanie paczki FPS…".into();std::thread::spawn(move||{let r=engine::mods(&dir,&mc,loader).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}

 if ui.button(tr("Folder modów")).clicked(){self.status=ui_shell::open_folder(&active_dir.join("mods")).unwrap_or_else(|e|e);}
 if ui.add_enabled(self.mod_scan.is_none()&&self.work.is_none()&&self.rx.is_none(),egui::Button::new(tr("Odśwież"))).clicked(){self.mod_view=None;self.mod_cache=None;self.mod_scan=None;self.mod_error=None;}
 });
 if active_version&&loader=="vanilla"{ui.colored_label(ui_shell::GOLD,tr("Wybierz Fabric, Forge lub inny modloader, aby korzystać z paczki FPS."));}
 if active_version{if let Some(detected)=view.loader{if detected!=loader&&!(loader=="quilt"&&detected=="fabric"){ui.label(format!("{}: {detected}",tr("Wykryty modloader")));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(format!("{}: {detected}",tr("Użyj wykrytego modloadera")))).clicked(){let dir=self.cfg.active();self.cfg.fabric=detected=="fabric";self.cfg.quilt=detected=="quilt";self.cfg.forge=detected=="forge";self.cfg.neo=detected=="neoforge";self.cfg.set_active(dir);self.save();}}}if loader!="vanilla"&&ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&view.off>0,egui::Button::new(tr("Włącz zgodne mody"))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Włączanie modów…".into();let mc=browsing.clone();std::thread::spawn(move||{let r=mod_library::enable_compatible_version(&dir,loader,&mc).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}}

 ui.add_space(12.);
 ui.horizontal_wrapped(|ui|{if ui.add_sized([260.,32.],egui::TextEdit::singleline(&mut self.mod_search).hint_text(tr("Szukaj moda…"))).changed(){self.mod_page=0;}for(i,t) in [tr("Wszystkie"),tr("Włączone"),tr("Wyłączone"),tr("Zestawy")].iter().enumerate(){if ui.selectable_label(self.mod_filter==i,*t).clicked(){self.mod_filter=i;self.mod_page=0;}}});
 ui.separator();
 let view=self.library_view(&rows,&active_dir);
 let visible=&view.visible;
 if visible.is_empty(){if let Some(err)=&self.mod_error{ui.colored_label(ui_shell::GOLD,tr("Nie udało się odczytać modów."));ui.label(err);}else if self.mod_scan.is_some()||self.mod_cache.is_none(){ui.label(tr("Wczytywanie modów…"));}else if rows.is_empty(){ui.label(tr("W tej instancji nie znaleziono plików modów."));ui.label(tr("Wybierz wcześniejszy import z listy folderów powyżej."));}else{ui.label(tr("Brak wyników wyszukiwania."));}}
 else{
 let columns=if ui.available_width()>=780.{2}else{1};
 let per_page=(((ui.available_height()-106.).max(64.)/64.).floor() as usize).clamp(1,16)*columns;
 let pages=visible.len().div_ceil(per_page);self.mod_page=self.mod_page.min(pages.saturating_sub(1));
 ui.horizontal(|ui|{if ui.add_enabled(self.mod_page>0,egui::Button::new("◀")).clicked(){self.mod_page-=1;}ui.label(format!("{} {} / {}   ·   {} {}",tr("Strona"),self.mod_page+1,pages,visible.len(),tr("wyników")));if ui.add_enabled(self.mod_page+1<pages,egui::Button::new("▶")).clicked(){self.mod_page+=1;}});
 let first=self.mod_page*per_page;let end=(first+per_page).min(visible.len());
 let card_width=(ui.available_width()-ui.spacing().item_spacing.x*(columns-1) as f32)/columns as f32;
 for start in (first..end).step_by(columns){ui.horizontal(|ui|{for i in start..(start+columns).min(end){let row=&rows[visible[i]];ui.push_id(&row.path,|ui|{
 egui::Frame::new().fill(egui::Color32::from_rgb(26,27,29)).stroke(egui::Stroke::new(1.,egui::Color32::from_rgb(42,43,47))).corner_radius(8).inner_margin(5).show(ui,|ui|{ui.set_width((card_width-12.).max(150.));
 ui.allocate_ui_with_layout(egui::vec2(ui.available_width(),38.),egui::Layout::left_to_right(egui::Align::Center),|ui|{
 let nested=!mod_library::is_root_mod(&active_dir,row);let compatible=mod_library::supports(row,loader);let color=if row.enabled&&!nested{ui_shell::GREEN}else{ui_shell::MUTED};
 let click=ui.add_enabled(active_version&&!nested&&self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&self.mod_error.is_none(),egui::Button::new(egui::RichText::new(if nested{tr("ZESTAW")}else if row.enabled{"ON"}else{"OFF"}).strong().color(if row.enabled&&!nested{egui::Color32::from_rgb(12,12,10)}else{ui_shell::MUTED})).fill(if row.enabled&&!nested{ui_shell::GREEN}else{egui::Color32::from_rgb(42,42,39)}).min_size(egui::vec2(65.,34.))).clicked();
 if click{
 let dir=active_dir.clone();let row=row.clone();let mc=browsing.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Zmienianie stanu moda…".into();
 std::thread::spawn(move||{let r=(||->Result<String,String>{let fresh=mod_library::scan(&dir).map_err(|e|e.to_string())?;let current=fresh.iter().find(|r|r.path==row.path&&r.enabled==row.enabled).ok_or("Lista modów zmieniła się. Odśwież widok.")?;
 if !current.enabled&&(!mod_library::version_matches(&dir,current,&mc)||current.error.is_some()||!mod_library::supports(current,loader)||fresh.iter().any(|other|other.enabled&&!other.ids.is_disjoint(&current.ids))){return Err("Nie można włączyć: niezgodny modloader lub duplikat.".into())}
 instances::toggle_mod(&dir,&current.path).map(|p|format!("Zmieniono stan: {}",p.file_name().unwrap_or_default().to_string_lossy())).map_err(|e|e.to_string())})();let _=tx.send(Event::Done(r,false));});
 }
 ui.vertical(|ui|{ui.set_width(ui.available_width());let title=row.ids.iter().next().map(String::as_str).unwrap_or(&row.name);let short=title.chars().take(64).collect::<String>();ui.add(egui::Label::new(egui::RichText::new(short).strong().size(15.)).truncate()).on_hover_text(title);
 let relative=row.path.strip_prefix(active_dir.join("mods")).or_else(|_|row.path.strip_prefix(&active_dir)).unwrap_or(&row.path).display().to_string();let name=relative.chars().take(100).collect::<String>();let state=if row.error.is_some(){tr("Nieznany mod")}else if nested{if row.enabled{tr("Podfolder · plik JAR")}else{tr("Podfolder · wyłączony plik")}}else if !compatible{tr("Inny modloader")}else if row.enabled{tr("Włączony")}else{tr("Wyłączony")};
 ui.add(egui::Label::new(egui::RichText::new(format!("{state}  ·  {name}")).size(11.).color(if compatible&&row.error.is_none(){color}else{ui_shell::GOLD})).truncate()).on_hover_text(&relative);});
 });
 });});}});}
 }
 ui.add_space(4.);
 ui.menu_button(tr("Narzędzia modów"),|ui|{if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none()&&active_version&&loader!="vanilla",egui::Button::new(tr("Sprawdź aktualizacje modów"))).on_hover_text(tr("Sprawdza sumy SHA-1 aktywnych modów w Modrinth.")).clicked(){let dir=active_dir.clone();let mc=self.cfg.mc.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Checking mod updates…".into();self.status_open=true;std::thread::spawn(move||{let _=tx.send(Event::Done(engine::check_mod_updates(&dir,&mc,loader).map_err(|e|e.to_string()),false));});}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Sprawdź zależności"))).clicked(){let dir=active_dir.clone();let mc=self.cfg.mc.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);std::thread::spawn(move||{let _=tx.send(Event::Done(mod_library::dependency_report(&dir,&mc,loader).map_err(|e|e.to_string()),false));});self.status_open=true;}ui.label(tr("Zamknij Minecraft przed zmianami. Paczka FPS wysyła sumy kontrolne aktywnych modów do Modrinth."));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Sprawdź konflikty"))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Sprawdzanie konfliktów…".into();self.status_open=true;std::thread::spawn(move||{let issues=performance::audit(&dir);let status=if issues.is_empty(){"Brak wykrytych konfliktów".into()}else{issues.join("\n")};let _=tx.send(Event::Done(Ok(status),false));});}});
},2=>{
 ui_shell::panel(ui,|ui|{ui.heading("Discord Rich Presence");let before=self.cfg.discord_rpc;ui.checkbox(&mut self.cfg.discord_rpc,tr("Pokazuj Venbu w Discordzie"));if before!=self.cfg.discord_rpc{self.save();}ui.label(tr("Identyfikator aplikacji Discord"));let edit=ui.add(egui::TextEdit::singleline(&mut self.cfg.discord_app_id).char_limit(20).desired_width(220.));if edit.lost_focus(){self.save();}if self.cfg.discord_rpc&&!presence::valid_id(&self.cfg.discord_app_id){ui.colored_label(ui_shell::GOLD,tr("Wprowadź prawidłowy identyfikator aplikacji Discord."));}ui.label(tr("Udostępnia tylko nazwę launchera. Nie udostępnia konta ani serwera."));});ui.add_space(12.);
 ui_shell::panel(ui,|ui|{ui.horizontal_wrapped(|ui|{let before=self.cfg.ui_zoom;ui.label(tr("Skala interfejsu"));ui.add(egui::Slider::new(&mut self.cfg.ui_zoom,0.85..=1.30).step_by(0.05));if before!=self.cfg.ui_zoom{ctx.set_zoom_factor(self.cfg.ui_zoom);self.save();}});let before=self.cfg.remember_accounts;ui.checkbox(&mut self.cfg.remember_accounts,tr("Bezpiecznie zapamiętuj konta dla tego użytkownika Windows"));if before!=self.cfg.remember_accounts{self.persist_accounts();self.save();}ui.label(tr("Zapisane sesje wygasają i mogą wymagać ponownego logowania."));let before=self.cfg.isolate_versions;ui.checkbox(&mut self.cfg.isolate_versions,tr("Oddzielne instancje według wersji i modloadera"));if before!=self.cfg.isolate_versions{if self.cfg.isolate_versions{self.cfg.selected_folder=None;}self.reset_mods();self.save();}});ui.add_space(12.);
 ui_shell::panel(ui,|ui|{ui.horizontal_wrapped(|ui|{ui.label(egui::RichText::new(tr("Język")).size(18.).strong());let before=self.cfg.language;egui::ComboBox::from_id_salt("interface-language").width(200.).selected_text(self.cfg.language.name()).show_ui(ui,|ui|{for language in i18n::Language::ALL{ui.selectable_value(&mut self.cfg.language,language,language.name());}});if before!=self.cfg.language{i18n::set(self.cfg.language);self.save();ctx.request_repaint();}});});ui.add_space(12.);
 ui.columns(2,|cols|{ui_shell::panel(&mut cols[0],|ui|{ui.heading(tr("Pamięć RAM"));ui.checkbox(&mut self.cfg.smart_ram,tr("Automatycznie dobieraj RAM"));ui.label(tr("RAM GB"));centered_control(ui,|ui|{ui.spacing_mut().slider_width=250.;ui.add_enabled(!self.cfg.smart_ram,egui::Slider::new(&mut self.cfg.ram,2..=16));});ui.checkbox(&mut self.cfg.zgc,tr("Eksperymentalna optymalizacja pamięci (Java 21+)"));if ui.add(egui::Button::new(tr("Informacje o komputerze")).min_size(egui::vec2(240.,34.))).clicked(){let(t,a)=performance::memory();let p=performance::plan(t,a,performance::mod_count(&self.cfg.active()),if self.cfg.smart_ram{None}else{Some(self.cfg.ram)},self.cfg.zgc);let summary=format!("RAM: {} GB, dostępne: {} GB, gra: {} GB, GC (preferencja): {} · CPU: {} wątków",t,a,p.ram,p.collector,performance::logical_cpus());if self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(){let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status=summary.clone();std::thread::spawn(move||{let hw=performance::hardware_summary();let _=tx.send(Event::Done(Ok(format!("{summary} · {hw}")),false));});}else{self.status=summary;}}ui.checkbox(&mut self.cfg.close,tr("Zamknij Venbu po uruchomieniu"));});ui_shell::panel(&mut cols[1],|ui|{ui.heading(tr("Folder gry"));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Nowa instancja")).min_size(egui::vec2(240.,34.))).clicked(){match instances::create(&base().join("instances")){Ok(p)=>{self.cfg.set_active(p);self.reset_mods();self.save();self.status="Utworzono nową instancję; poprzedni folder pozostaje bez zmian".into();},Err(e)=>self.status=e.to_string()}}ui.label(self.cfg.active().display().to_string());if ui.add(egui::Button::new(tr("Wybierz folder")).min_size(egui::vec2(240.,34.))).clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){self.cfg.set_active(p);self.reset_mods();self.save();}}});});
 ui.add_space(12.);
 let before_core=self.cfg.core;
 ui_shell::panel(ui,|ui|{
  ui.heading(tr("Venbu Core · moduły"));
  ui.checkbox(&mut self.cfg.core.safe_mode,tr("Tryb awaryjny (bez adaptacji i metryk)"));
  ui.add_enabled_ui(!self.cfg.core.safe_mode,|ui|{
   for (bit,label) in [(1u8,tr("Adaptacja cząsteczek")),(2,tr("Adaptacja cieni")),(4,tr("Tryb przebudowy chunków")),(8,tr("Adaptacja zasięgu encji"))]{
    let mut enabled=self.cfg.core.modules&bit!=0;
    if ui.checkbox(&mut enabled,label).changed(){if enabled{self.cfg.core.modules|=bit;}else{self.cfg.core.modules&=!bit;}}
   }
   ui.checkbox(&mut self.cfg.core.smart_chunks,tr("Smart Chunks — eksperymentalny budżet przesyłania (singleplayer)"));
   ui.checkbox(&mut self.cfg.core.learn_modules,tr("Zapamiętuj kolejność skutecznych modułów"));
   ui.checkbox(&mut self.cfg.core.recover_start,tr("Jedna automatyczna próba awaryjna po błędzie startu"));
   ui.checkbox(&mut self.cfg.core.metrics,tr("Metryki wydajności"));ui.checkbox(&mut self.cfg.core.smart_gc,tr("Smart GC — dobór ZGC na podstawie poprzedniej sesji"));ui.add_enabled(self.cfg.core.metrics,egui::Checkbox::new(&mut self.cfg.core.gpu_timing,tr("Eksperymentalny pomiar czasu GPU")));
   ui.add_enabled(self.cfg.core.metrics,egui::Checkbox::new(&mut self.cfg.core.profile_render,tr("Eksperymentalny pomiar czasu render()")));
  });
  ui.label(tr("Moduły adaptacyjne działają w profilu Najwięcej FPS. Smart Chunks jest domyślnie wyłączony i nie działa przy Sodium/Embeddium. Pamięć modułów wymaga metryk. Zmiany obowiązują od następnego uruchomienia gry."));
 });
 if before_core!=self.cfg.core{self.save();}
 ui.add_space(12.);ui_shell::panel(ui,|ui|{ui.heading(tr("Grafika"));ui.checkbox(&mut self.cfg.apply_profile_on_launch,tr("Stosuj wybrany profil grafiki przy starcie"));ui.label(tr("Profil Własny nie zmienia ustawień gry."));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Przywróć kopię ustawień grafiki")).min_size(egui::vec2(240.,34.))).clicked(){self.status=engine::restore_options(&self.cfg.active()).map(|_|"Przywrócono ustawienia z kopii. Zamknij grę przed zmianami.".into()).unwrap_or_else(|e|e.to_string());}});
 ui.add_space(12.);ui_shell::panel(ui,|ui|{ui.collapsing(tr("Zaawansowane ustawienia konta"),|ui|{ui.label(tr("Publiczny identyfikator aplikacji Microsoft"));ui.add_sized([ui.available_width(),34.],egui::TextEdit::singleline(&mut self.cfg.client_id));ui.label(tr("Tokeny nie są zapisywane w ustawieniach."));});});
 },3=>{ui.columns(2,|cols|{ui_shell::panel(&mut cols[0],|ui|{ui.heading(tr("Performance Center"));
 if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Porównaj sesje FPS i frametime"))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Odczyt pomiarów…".into();self.perf_report=None;std::thread::spawn(move||{let result=benchmark::report(&dir);let _=tx.send(Event::Benchmark(result,dir));});}
 if let Some((path,report))=&self.perf_report{if *path==self.cfg.active(){ui.label(&report.summary);performance_chart(ui,"FPS",&report.current,&report.previous,0);performance_chart(ui,"p95 frametime (ms)",&report.current,&report.previous,1);}}
 ui.heading(tr("Diagnostyka"));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Eksportuj raport bez danych konta"))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);std::thread::spawn(move||{let _=tx.send(Event::Done(diagnostics::support_report(&dir,&base().join("reports")),false));});}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Usuń stare niepełne pobrania"))).on_hover_text(tr("Usuwa tylko przerwane pobrania starsze niż siedem dni.")).clicked(){let(tx,rx)=mpsc::channel();self.work=Some(rx);std::thread::spawn(move||{let _=tx.send(Event::Done(guardian::clean_partial_cache(&base().join("runtime")).map_err(|e|e.to_string()),false));});}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Sprawdź gotowość systemu"))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status_open=true;std::thread::spawn(move||{let _=tx.send(Event::Done(guardian::report(&base().join("runtime"),&dir).map_err(|e|e.to_string()),false));});}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Eksportuj wyniki FPS")).min_size(egui::vec2(240.,34.))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Analizowanie pomiarów Core…".into();std::thread::spawn(move||{let r=benchmark::analyze(&dir,&base().join("benchmarks")).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}if ui.add(egui::Button::new(tr("Otwórz folder benchmarków")).min_size(egui::vec2(240.,34.))).clicked(){let p=base().join("benchmarks");self.status=ui_shell::open_folder(&p).unwrap_or_else(|e|e);}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Sprawdź ostatni log gry")).min_size(egui::vec2(240.,34.))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Analizowanie logu gry…".into();std::thread::spawn(move||{let _=tx.send(Event::Done(diagnostics::inspect(&dir),false));});}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Napraw pliki gry")).min_size(egui::vec2(240.,34.))).clicked(){let mut cfg=self.cfg.clone();cfg.instance=cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Sprawdzanie integralności…".into();std::thread::spawn(move||{let mut stage=String::new();let r=engine::launch(&base().join("runtime"),&cfg.instance,cfg.ram,cfg.smart_ram,cfg.zgc,cfg.profile,false,cfg.core,None,&cfg.mc,cfg.fabric,cfg.quilt,cfg.forge,cfg.neo,|s|{stage=s.to_owned();let _=tx.send(Event::Status(stage.clone()));}).map(|_|"Weryfikacja plików zakończona (bez uruchamiania gry)".into()).map_err(|e|format!("{stage}: {e}"));let _=tx.send(Event::Done(r,false));});}});ui_shell::panel(&mut cols[1],|ui|{ui.heading(tr("Kopie zapasowe"));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Eksportuj przenośne ustawienia gry"))).clicked(){if let Some(folder)=rfd::FileDialog::new().pick_folder(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);std::thread::spawn(move||{let _=tx.send(Event::Done(extras::export_settings(&dir,&folder).map(|p|format!("Settings backup: {}",p.display())).map_err(|e|e.to_string()),false));});}}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Przywróć przenośne ustawienia gry"))).on_hover_text(tr("Zamknij grę. Obecne ustawienia zostaną zapisane w osobnej kopii.")).clicked(){if let Some(folder)=rfd::FileDialog::new().pick_folder(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);std::thread::spawn(move||{let _=tx.send(Event::Done(extras::restore_settings(&dir,&folder).map(|p|format!("Settings restored. Previous settings: {}",p.display())).map_err(|e|e.to_string()),false));});}}
ui.label(tr("Wybierz własny synchronizowany folder, aby utworzyć kopię w chmurze. Konta są wykluczone."));ui.label(tr("Zamknij grę przed wykonaniem kopii."));if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Kopia światów, modów i ustawień")).min_size(egui::vec2(260.,34.))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Tworzenie kopii instancji…".into();std::thread::spawn(move||{let r=instances::snapshot(&dir,&base().join("backups")).map(|p|format!("Kopia gotowa: {}",p.display())).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}if ui.add(egui::Button::new(tr("Otwórz folder kopii")).min_size(egui::vec2(260.,34.))).clicked(){let p=base().join("backups");self.status=ui_shell::open_folder(&p).unwrap_or_else(|e|e);}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Utwórz kopię ustawień i modów")).min_size(egui::vec2(260.,34.))).clicked(){let dir=self.cfg.active();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Tworzenie kopii…".into();std::thread::spawn(move||{let r=instances::backup(&dir,&base().join("backups")).map(|p|format!("Kopia gotowa: {}",p.display())).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}});});},_=>{
 ui_shell::panel(ui,|ui|{ui.heading(tr("Aktualizacje"));if distribution::store_managed(){ui.label(tr("Aktualizacje tej instalacji obsługuje Microsoft Store."));}else{ui.label(tr("Nowe wydania są sprawdzane przy każdym uruchomieniu."));ui.checkbox(&mut self.cfg.auto_prepare_updates,tr("Automatycznie pobieraj i przygotowuj aktualizacje"));ui.label(tr("Aktualizacja wymaga Twojej zgody na restart."));if !self.update_notice.is_empty(){ui.label(tr(&self.update_notice));}if ui.add_enabled(self.update_idle(),egui::Button::new(tr("Sprawdź aktualizacje")).min_size(egui::vec2(240.,34.))).clicked(){self.check_updates(ctx);}if let Some(u)=self.pending_update.clone(){ui.label(format!("{}: {}",tr("Dostępna wersja"),u.tag));if ui.add_enabled(self.update_idle(),egui::Button::new(if self.installed_update.is_some(){tr("Uruchom nową wersję")}else{tr("Zaktualizuj i uruchom ponownie")}).min_size(egui::vec2(240.,34.))).clicked(){self.apply_update(u.clone());}if ui.add_enabled(self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none(),egui::Button::new(tr("Pobierz zweryfikowany pakiet")).min_size(egui::vec2(240.,34.))).clicked(){let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Pobieranie i weryfikacja SHA-256…".into();std::thread::spawn(move||{let r=updater::download(&u,&base().join("updates")).map(|p|format!("Pakiet gotowy: {}. Rozpakuj po zamknięciu launchera.",p.display())).map_err(|e|e.to_string());let _=tx.send(Event::Done(r,false));});}}if ui.add(egui::Button::new(tr("Otwórz folder aktualizacji")).min_size(egui::vec2(240.,34.))).clicked(){let p=base().join("updates");self.status=ui_shell::open_folder(&p).unwrap_or_else(|e|e);}}});
 ui.add_space(12.);ui_shell::panel(ui,|ui|{if ui.button(tr("Informacje o licencjach")).clicked(){self.status=selftest::export_notices(&base()).map(|p|format!("Informacje o licencjach: {}",p.display())).unwrap_or_else(|e|e.to_string());}ui.label(tr("Venbu jest niezależnym launcherem, nie jest produktem Mojang ani Microsoft."));});
 }}
 if self.tab==2||self.tab==4{ui.add_space(12.);if ui.add_sized([220.,38.],egui::Button::new(tr("Zapisz ustawienia"))).clicked(){self.save();}}
 
 };
 if tab==1{page(ui);}else{egui::ScrollArea::vertical().id_salt(("page_scroll",tab)).auto_shrink([false,false]).show(ui,|ui|page(ui));}
 });}}
impl App{
 fn folder_picker(&mut self,ui:&mut egui::Ui){
  let active=self.cfg.active();
  if self.folder_cache.as_ref().is_none_or(|(t,_)|t.elapsed()>=std::time::Duration::from_secs(2)){
   self.folder_cache=Some((std::time::Instant::now(),self.cfg.remembered()));
  }
  let paths=self.folder_cache.as_ref().map(|(_,p)|p.clone()).unwrap_or_default();
  let idle=self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none();
  ui_shell::panel(ui,|ui|{
   ui.label(egui::RichText::new(tr("INSTANCJA GRY")).size(11.).strong().color(ui_shell::MUTED));
   ui.label(self.cfg.label(&active)).on_hover_text(active.display().to_string());
   ui.add_enabled_ui(idle,|ui|{
    ui.horizontal_wrapped(|ui|{
     egui::ComboBox::from_id_salt(("instances",self.tab)).width(230.).selected_text(self.cfg.label(&active)).show_ui(ui,|ui|{
      for p in &paths{
       if ui.add_enabled_ui(p.is_dir(),|ui|ui.selectable_label(p==&active,self.cfg.label(p))).inner.on_hover_text(p.display().to_string()).clicked(){
        self.cfg.set_active(p.clone());self.reset_mods();self.save();
       }
      }
      if ui.selectable_label(self.cfg.selected_folder.is_none()&&!self.cfg.instances.contains_key(&self.cfg.key()),tr("Domyślna dla wersji gry")).clicked(){self.cfg.select_default();self.reset_mods();self.save();}
     });
     if ui.button(tr("Wybierz folder gry")).clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){let p=if p.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("mods")){p.parent().unwrap_or(&p).to_path_buf()}else{p};self.cfg.set_active(p);self.reset_mods();self.save();}}
    });
    ui.collapsing(tr("Wykryte launchery"),|ui|{if ui.button(tr("Odśwież")).clicked(){self.detected_imports=extras::discover();}for (name,path) in self.detected_imports.clone(){if ui.button(format!("{name}: {}",path.display())).clicked(){let(tx,rx)=mpsc::channel();self.rx=Some(rx);self.import_key=Some(self.cfg.key());let dst=base().join("imports");std::thread::spawn(move||{let _=tx.send(migration::import(&path,&dst));});}}});
    ui.collapsing(tr("Zarządzaj importami i folderami"),|ui|{
     ui.label(tr("Nazwy i usuwanie z listy nie zmieniają plików gry."));
     if paths.is_empty(){ui.label(tr("Brak zapisanych importów."));}
     egui::ScrollArea::vertical().id_salt(("folder-management",self.tab)).max_height(240.).show(ui,|ui|{
      for p in &paths{
       ui.push_id(p,|ui|{
        ui.horizontal_wrapped(|ui|{
         let name=self.cfg.label(p);
         let label=if !p.is_dir(){format!("{name} (brak folderu)")}else if p==&active{format!("{name} (aktywny)")}else{name};
         ui.label(label).on_hover_text(p.display().to_string());
         if ui.small_button(tr("Zmień nazwę")).clicked(){self.folder_edit=Some((p.clone(),self.cfg.label(p)));self.folder_remove=None;}
         if ui.add_enabled(p.is_dir(),egui::Button::new(tr("Folder")).small()).clicked(){self.status=ui_shell::open_folder(p).unwrap_or_else(|e|e);}
         if ui.small_button(tr("Usuń z listy")).clicked(){self.folder_remove=Some(p.clone());self.folder_edit=None;}
        });
       });
       ui.separator();
      }
     });
     if let Some((p,mut name))=self.folder_edit.take(){
      ui.label(format!("Nazwa: {}",self.cfg.label(&p)));
      ui.add(egui::TextEdit::singleline(&mut name).char_limit(80));
      let mut keep=true;
      ui.horizontal(|ui|{
       if ui.button(tr("Zapisz nazwę")).clicked(){match self.cfg.rename_folder(&p,&name){Ok(())=>{self.folder_cache=None;self.save();self.status="Zmieniono nazwę instancji.".into();keep=false;},Err(e)=>self.status=e}}
       if ui.button(tr("Anuluj")).clicked(){keep=false;}
      });
      if keep{self.folder_edit=Some((p,name));}
     }
     if let Some(p)=self.folder_remove.clone(){
      ui.label(format!("{} — {}",self.cfg.label(&p),tr("Czy usunąć wpis z listy? Pliki pozostaną na dysku.")));
      ui.horizontal(|ui|{
       if ui.button(tr("Potwierdź usunięcie")).clicked(){self.cfg.forget_folder(&p);self.folder_remove=None;self.reset_mods();self.save();self.status="Usunięto wpis z listy. Pliki gry zachowano.".into();}
       if ui.button(tr("Anuluj")).clicked(){self.folder_remove=None;}
      });
     }
    });
   });
  });
 }
 fn persist_accounts(&mut self){let result=if self.cfg.remember_accounts{account_vault::save(&base(),&self.cfg.client_id,&self.accounts)}else{account_vault::clear(&base())};if result.is_err(){self.status="Could not update secure account storage".into();}}
 fn library_view(&mut self,rows:&std::sync::Arc<Vec<mod_library::ModFile>>,dir:&Path)->std::sync::Arc<mod_library::LibraryView>{
  let query=self.mod_search.trim().to_lowercase();
  if let Some(view)=&self.mod_view{if view.matches_scoped(rows,dir,&query,self.mod_filter,self.mod_folder.as_deref(),&self.cfg.mc){return view.clone()}}
  let view=std::sync::Arc::new(if let Some(groups)=self.mod_view.as_ref().and_then(|v|v.reusable_groups(rows,dir,&self.cfg.mc)){mod_library::LibraryView::scoped_cached(rows.clone(),dir,&query,self.mod_filter,self.mod_folder.as_deref(),&self.cfg.mc,groups)}else{mod_library::LibraryView::scoped(rows.clone(),dir,&query,self.mod_filter,self.mod_folder.as_deref(),&self.cfg.mc)});self.mod_view=Some(view.clone());view
 }
 fn reset_mods(&mut self){self.browser_open=false;self.browser_context.clear();self.browser_results.clear();self.browser_icons.clear();self.mod_view=None;self.folder_cache=None;self.mod_sets.clear();self.mod_cache=None;self.mod_scan=None;self.mod_error=None;self.mod_search.clear();self.mod_filter=0;self.mod_page=0;self.mod_folder=Some(self.cfg.mc.clone());self.mod_folder_page=0;}
}
#[cfg(test)]mod instance_binding_tests{
 use super::*;
 #[test]fn imported_folder_survives_loader_version_and_settings(){let mut c=Config::default();let p=PathBuf::from("test-import");c.set_active(p.clone());c.mc="1.21".into();c.fabric=false;c.forge=true;assert_eq!(c.active(),p);let c:Config=serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();assert_eq!(c.active(),p);}
 #[test]fn import_names_and_forgetting_survive_restart(){
  let root=std::env::temp_dir().join(format!("venbu-folder-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
  let p=root.join("import-test");std::fs::create_dir_all(p.join("mods")).unwrap();
  std::fs::write(p.join("mods/a.jar"),b"unchanged").unwrap();
  let p=p.canonicalize().unwrap();
  let mut c=Config::default();c.set_active(p.clone());c.rename_folder(&p,"  Practice  ").unwrap();
  assert!(c.rename_folder(&p," ").is_err());assert!(c.rename_folder(&p,"a\nb").is_err());
  let mut c:Config=serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
  assert_eq!(c.label(&p),"Practice");assert_eq!(c.remembered_at(&root),vec![p.clone()]);
  c.forget_folder(&p);assert_ne!(c.active(),p);assert!(c.remembered_at(&root).is_empty());
  let mut c:Config=serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
  assert!(c.remembered_at(&root).is_empty());assert_eq!(std::fs::read(p.join("mods/a.jar")).unwrap(),b"unchanged");
  c.set_active(p.clone());assert_eq!(c.remembered_at(&root),vec![p]);std::fs::remove_dir_all(root).unwrap();
 }
 #[test]fn default_selection_preserves_previous_folders(){
  let mut c=Config::default();let first=PathBuf::from("test-folder-a");let second=PathBuf::from("test-folder-b");
  c.set_active(first.clone());c.set_active(second.clone());c.select_default();
  assert!(c.selected_folder.is_none());assert!(!c.instances.contains_key(&c.key()));
  assert!(c.known_folders.contains(&first));assert!(c.known_folders.contains(&second));
 }

}
fn main()->eframe::Result {let args=std::env::args().skip(1).collect::<Vec<_>>();if args.first().is_some_and(|a|a=="--update-supervisor"){std::process::exit(if updater::supervise(&args[1..]).is_ok(){0}else{1})}let update_ack=if args.len()==2&&args[0]=="--update-child"&&updater::valid_ack(&args[1]){Some(args[1].clone())}else{None};let rolled_back=args.first().is_some_and(|a|a=="--rollback-return");if std::env::args_os().any(|a|a=="--self-test"){std::process::exit(if selftest::run().is_ok(){0}else{1})}let Some(_guard)=singleton::acquire()else{return Ok(())};let (mut cfg,notice)=settings::load::<Config>(&base());cfg.normalize();eframe::run_native("Venbu Launcher",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1320.,820.]).with_min_inner_size([1080.,700.]).with_icon(std::sync::Arc::new(egui::IconData{rgba:branding::rgba(64),width:64,height:64})),..Default::default()},Box::new(move|cc|{configure_theme(&cc.egui_ctx);let logo=cc.egui_ctx.load_texture("venbu-mark",egui::ColorImage::from_rgba_unmultiplied([96,96],&branding::rgba(96)),egui::TextureOptions::LINEAR);cc.egui_ctx.set_zoom_factor(cfg.ui_zoom);let accounts=if cfg.remember_accounts{account_vault::load(&base(),&cfg.client_id).unwrap_or_default()}else{vec![]};let account=accounts.first().cloned();let mut app=App{presence:presence::Controller::default(),update_ack:update_ack.map(|id|(id,std::time::Instant::now())),accounts,browser_open:false,browser_query:String::new(),browser_results:vec![],browser_icons:Default::default(),browser_context:String::new(),browser_offset:0,browser_page:0,detected_imports:extras::discover(),login_cancel:None,login_device:None,perf_report:None,mod_view:None,mod_context:None,folder_cache:None,folder_edit:None,folder_remove:None,settings_error:None,status_open:false,mod_error:None,mod_sets:Vec::new(),mod_search:String::new(),mod_filter:0,mod_page:0,mod_folder:None,mod_folder_page:0,mod_scan:None,mod_cache:None,logo,versions:["1.21.4","1.21.3","1.21.2","1.21.1","1.21","1.20.6"].into_iter().map(|v|(v.into(),"release".into())).collect(),catalog_rx:None,version_query:String::new(),snapshots:false,account,work:None,cfg,tab:0,status:if rolled_back{"Przywrócono poprzednią wersję po nieudanej aktualizacji.".into()}else{notice.unwrap_or_default()},pending_update:None,installed_update:None,update_check_rx:None,update_notice:String::new(),update_auto_pending:false,update_busy:false,rx:None,import_key:None};app.refresh_catalog();if !distribution::store_managed(){app.check_updates(&cc.egui_ctx);}Ok(Box::new(app))}))}

fn configure_theme(ctx:&egui::Context){
 let mut style=(*ctx.style()).clone();
 style.spacing.item_spacing=egui::vec2(10.,8.);
 style.text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(15.));
 style.text_styles.insert(egui::TextStyle::Button,egui::FontId::proportional(14.));
 style.text_styles.insert(egui::TextStyle::Heading,egui::FontId::proportional(21.));
 style.spacing.window_margin=egui::Margin::same(18);
 style.spacing.button_padding=egui::vec2(14.,8.);
 style.spacing.interact_size.y=34.;
 let mut v=egui::Visuals::dark();
 v.override_text_color=None;
 v.widgets.noninteractive.fg_stroke.color=egui::Color32::from_rgb(220,224,231);
 v.widgets.inactive.fg_stroke.color=egui::Color32::from_rgb(235,238,244);
 v.panel_fill=egui::Color32::from_rgb(17,18,20);
 v.window_fill=egui::Color32::from_rgb(26,27,30);
 v.extreme_bg_color=egui::Color32::from_rgb(12,13,15);
 v.selection.bg_fill=egui::Color32::from_rgb(100,77,0);
 v.widgets.inactive.bg_fill=egui::Color32::from_rgb(35,37,41);
 v.widgets.inactive.weak_bg_fill=egui::Color32::from_rgb(35,37,41);
 v.widgets.hovered.bg_fill=egui::Color32::from_rgb(71,61,22);
 v.widgets.hovered.weak_bg_fill=egui::Color32::from_rgb(71,61,22);
 v.widgets.active.bg_fill=egui::Color32::from_rgb(91,74,14);
 v.widgets.active.weak_bg_fill=egui::Color32::from_rgb(91,74,14);
 for w in [&mut v.widgets.inactive,&mut v.widgets.hovered,&mut v.widgets.active] {w.corner_radius=egui::CornerRadius::same(8);}
 style.visuals=v;
 ctx.set_style(style);
}

// Reserve a centered, fixed-width row for controls whose internal layout is horizontal.
fn centered_control(ui:&mut egui::Ui,add:impl FnOnce(&mut egui::Ui)){
 let width=ui.available_width().min(240.);ui.allocate_ui_with_layout(egui::vec2(width,34.),egui::Layout::left_to_right(egui::Align::Center),|ui|{ui.set_max_width(width);add(ui);});
}


fn performance_chart(ui:&mut egui::Ui,label:&str,current:&[(f64,f64)],previous:&[(f64,f64)],metric:usize){
 let val=|p:&(f64,f64)|if metric==0{p.0}else{p.1};
 let max=current.iter().chain(previous.iter()).map(val).fold(1.0_f64,f64::max);
 ui.label(format!("{label} · {} 0–{max:.1}",tr("Skala")));
 let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width().max(20.),82.),egui::Sense::hover());
 let painter=ui.painter_at(rect);
 painter.rect_filled(rect,4.,egui::Color32::from_rgb(28,27,26));
 for (data,color) in [(previous,egui::Color32::GRAY),(current,ui_shell::GOLD)]{
  let step=(data.len()/240).max(1);
  let point=|i:usize,p:&(f64,f64)|egui::pos2(rect.left()+rect.width()*i as f32/data.len().saturating_sub(1).max(1) as f32,rect.bottom()-rect.height()*(val(p)/max) as f32);
  let mut last=None;
  for(i,p)in data.iter().enumerate().step_by(step){let pos=point(i,p);if let Some(old)=last{painter.line_segment([old,pos],egui::Stroke::new(1.4,color));}else{painter.circle_filled(pos,2.,color);}last=Some(pos);}
  if let(Some(old),Some(p))=(last,data.last()){painter.line_segment([old,point(data.len()-1,p)],egui::Stroke::new(1.4,color));}
 }
 ui.label(tr("Złoty: bieżąca · szary: poprzednia · oś X: względna kolejność próbek"));
}

#[cfg(test)]mod language_settings_tests{use super::*;#[test]fn legacy_config_and_roundtrip(){let mut c:Config=serde_json::from_str("{}").unwrap();assert_eq!(c.language,i18n::Language::En);c.language=i18n::Language::De;let restored:Config=serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();assert_eq!(restored.language,i18n::Language::De);}}

impl App{
 fn onboarding(&mut self,ctx:&egui::Context){
  if self.cfg.onboarding_done{return}
  egui::Window::new(tr("Witaj w Venbu")).id(egui::Id::new("onboarding")).collapsible(false).resizable(false).default_width(420.).show(ctx,|ui|{
   ui.label(tr("Wybierz język, zaloguj się do Microsoft i zaimportuj instancję Minecraft."));
   for language in i18n::Language::ALL{if ui.selectable_label(self.cfg.language==language,language.name()).clicked(){self.cfg.language=language;i18n::set(language);}}
   if ui.button(tr("Rozpocznij")).clicked(){self.cfg.onboarding_done=true;self.save();}
  });
 }
 fn modrinth_browser(&mut self,ui:&mut egui::Ui,ctx:&egui::Context,loader:&'static str){
  ui.horizontal(|ui|{
   if ui.button("←").clicked(){self.browser_open=false;}
   ui.heading(tr("Przeglądaj Modrinth"));
   ui.label(format!("{} · {loader}",self.cfg.mc));
  });
  let idle=self.work.is_none()&&self.rx.is_none()&&self.mod_scan.is_none();
  let mut search=false;
  ui.horizontal(|ui|{
   let edit=ui.add_sized([260.,34.],egui::TextEdit::singleline(&mut self.browser_query).char_limit(128).hint_text(tr("Szukaj moda…")));
   if ui.add_enabled(idle,egui::Button::new(tr("Szukaj"))).clicked()||idle&&edit.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter)){self.browser_offset=0;search=true;}
  });
  if self.browser_context==self.cfg.key(){
   let rows=((ui.available_height()-100.).max(112.)/112.).floor() as usize;
   let per=rows.clamp(1,6);let pages=self.browser_results.len().div_ceil(per).max(1);self.browser_page=self.browser_page.min(pages-1);
   ui.horizontal(|ui|{
    if ui.add_enabled(idle&&self.browser_offset>=12,egui::Button::new("«")).clicked(){self.browser_offset-=12;search=true;}
    if ui.add_enabled(self.browser_page>0,egui::Button::new("←")).clicked(){self.browser_page-=1;}
    ui.label(format!("{} / {}",self.browser_page+1,pages));
    if ui.add_enabled(self.browser_page+1<pages,egui::Button::new("→")).clicked(){self.browser_page+=1;}
    if ui.add_enabled(idle&&self.browser_results.len()==12&&self.browser_offset<984,egui::Button::new("»")).clicked(){self.browser_offset+=12;search=true;}
   });
   for hit in self.browser_results.iter().skip(self.browser_page*per).take(per){
    ui_shell::panel(ui,|ui|{
     ui.horizontal_wrapped(|ui|{if let Some(icon)=self.browser_icons.get(&hit.project){ui.image((icon.id(),egui::vec2(36.,36.)));}else{ui.label(egui::RichText::new("◈").size(23.).color(ui_shell::GOLD));}ui.heading(&hit.title);ui.label(format!("{} · {} downloads",hit.author,hit.downloads));
      if ui.add_enabled(idle&&self.work.is_none(),egui::Button::new(tr("Zainstaluj"))).clicked(){let dir=self.cfg.active();let mc=self.cfg.mc.clone();let project=hit.project.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Installing mod and required dependencies…".into();std::thread::spawn(move||{let _=tx.send(Event::Done(engine::install_project(&dir,&mc,loader,&project).map_err(|e|e.to_string()),false));});}
      if ui.add_enabled(idle&&self.work.is_none(),egui::Button::new(tr("Aktualizuj zainstalowany"))).on_hover_text(tr("Aktualizuje jeden mod i zachowuje poprzedni JAR.")).clicked(){let dir=self.cfg.active();let mc=self.cfg.mc.clone();let project=hit.project.clone();let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Checking installed project and downloading update…".into();std::thread::spawn(move||{let _=tx.send(Event::Done(engine::update_project(&dir,&mc,loader,&project).map_err(|e|e.to_string()),false));});}
     });
     ui.add(egui::Label::new(&hit.description).truncate()).on_hover_text(&hit.description);
    });
   }
  }
  if search&&idle{
   let query=self.browser_query.clone();let mc=self.cfg.mc.clone();let key=self.cfg.key();let offset=self.browser_offset;
   let(tx,rx)=mpsc::channel();self.work=Some(rx);self.status="Searching Modrinth…".into();let ctx=ctx.clone();std::thread::spawn(move||{let _=tx.send(Event::ModSearch(engine::search_mods(&query,&mc,loader,offset).map_err(|e|e.to_string()),key));ctx.request_repaint();});
  }
 }
}

#[cfg(test)]mod isolated_instance_tests{use super::*;#[test]fn keeps_selected_import_per_version(){let mut c=Config::default();c.isolate_versions=true;let p=PathBuf::from("first-version");c.set_active(p.clone());c.mc="1.21".into();assert_ne!(c.active(),p);c.mc="1.21.4".into();assert_eq!(c.active(),p);}}
