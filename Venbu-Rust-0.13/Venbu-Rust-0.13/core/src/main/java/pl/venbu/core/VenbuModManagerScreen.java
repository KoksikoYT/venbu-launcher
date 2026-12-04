package pl.venbu.core;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Locale;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.client.gui.widget.TextFieldWidget;
import net.minecraft.text.Text;

/** Original Venbu HUD controls and read-only loaded mod library. */
public final class VenbuModManagerScreen extends Screen {
 private record Entry(String id,String name,String version){}
 private final Screen parent;
 private List<Entry> loaded,filtered;
 private TextFieldWidget search;
 private int page,perPage=8;
 private boolean library=false,saveFailed=false;
 public VenbuModManagerScreen(Screen parent){super(Text.literal("Venbu Mod Manager"));this.parent=parent;}
 private void loadLibrary(){
  if(loaded!=null)return;
  var list=new ArrayList<Entry>();
  for(var container:FabricLoader.getInstance().getAllMods()){
   var m=container.getMetadata();list.add(new Entry(m.getId(),m.getName(),m.getVersion().getFriendlyString()));
  }
  list.sort(Comparator.comparing(Entry::name,String.CASE_INSENSITIVE_ORDER).thenComparing(Entry::id));
  loaded=List.copyOf(list);filtered=loaded;
 }
 private void rebuild(){clearChildren();init();}
 private void save(){saveFailed=!HudSettings.save();}
 private void toggle(int i,ButtonWidget button){
  var w=HudSettings.widget(HudSettings.get(client),i);w.enabled=!w.enabled;button.setMessage(Text.literal(w.enabled?"WŁ.":"WYŁ."));save();
 }
 @Override protected void init(){
  int w=Math.max(100,Math.min(560,width-24)),x=(width-w)/2;
  int tab=(w-8)/3;
  addDrawableChild(ButtonWidget.builder(Text.literal("Moduły HUD"),b->{library=false;rebuild();}).dimensions(x,29,tab,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal("Lista modów"),b->{library=true;rebuild();}).dimensions(x+tab+4,29,tab,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal("Edytuj HUD"),b->client.setScreen(new HudEditorScreen(this))).dimensions(x+2*(tab+4),29,tab,20).build());
  if(!library){
   var p=HudSettings.get(client);
   int cols=2,card=(w-6)/cols,rowHeight=26;
   for(int i=0;i<HudSettings.KEYS.length;i++){
    final int index=i;
    int bx=x+(i%cols)*(card+6),by=57+(i/cols)*rowHeight;
    var state=HudSettings.widget(p,i);
    addDrawableChild(ButtonWidget.builder(Text.literal(state.enabled?"WŁ.":"WYŁ."),b->toggle(index,b)).dimensions(bx+card-43,by,41,20).build());
    addDrawableChild(ButtonWidget.builder(Text.literal("⚙"),b->client.setScreen(new HudEditorScreen(this,index))).dimensions(bx+card-65,by,20,20).build());
   }
   addDrawableChild(ButtonWidget.builder(Text.literal(HudSettings.perServer()?"Profile: serwer":"Profile: globalny"),b->{HudSettings.toggleProfiles();rebuild();}).dimensions(x,height-34,Math.min(142,w/2),20).build());
   addDrawableChild(ButtonWidget.builder(Text.literal("Reset HUD"),b->{HudSettings.reset(client);rebuild();}).dimensions(x+w-76,height-34,76,20).build());
  }else{
   loadLibrary();
   String old=search==null?"":search.getText();
   perPage=Math.max(1,(height-132)/27);
   search=new TextFieldWidget(textRenderer,x,57,w,20,Text.literal("Szukaj modów"));
   search.setMaxLength(128);search.setText(old);search.setChangedListener(this::filter);addDrawableChild(search);
   addDrawableChild(ButtonWidget.builder(Text.literal("◀"),b->{if(page>0)page--;}).dimensions(x,height-34,42,20).build());
   addDrawableChild(ButtonWidget.builder(Text.literal("▶"),b->{if((page+1)*perPage<filtered.size())page++;}).dimensions(x+48,height-34,42,20).build());
   addDrawableChild(ButtonWidget.builder(Text.literal("Powrót"),b->close()).dimensions(x+w-76,height-34,76,20).build());
   filter(old);
  }
 }
 private void filter(String raw){
  String q=raw.toLowerCase(Locale.ROOT).trim();
  filtered=q.isEmpty()?loaded:loaded.stream().filter(e->e.name.toLowerCase(Locale.ROOT).contains(q)||e.id.toLowerCase(Locale.ROOT).contains(q)).toList();
  page=0;
 }
 @Override public void render(DrawContext c,int mouseX,int mouseY,float delta){
  c.fill(0,0,width,height,0xee101113);
  int w=Math.max(100,Math.min(560,width-24)),x=(width-w)/2;
  c.drawTextWithShadow(textRenderer,"VENBU / MOD MANAGER",x,11,0xffffca38);
  if(!library){
   int card=(w-6)/2;var p=HudSettings.get(client);
   for(int i=0;i<HudSettings.KEYS.length;i++){
    int bx=x+(i%2)*(card+6),by=57+(i/2)*26;
    c.fill(bx,by,bx+card,by+20,0xff222429);
    c.fill(bx,by,bx+2,by+20,HudSettings.widget(p,i).enabled?0xffffca38:0xff666970);
    c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(HudSettings.NAMES[i],Math.max(0,card-72)),bx+5,by+6,0xffeeeeee);
   }
   c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth("Prawy Shift: zamknij | ⚙: ustawienia osobne dla każdego modułu",w),x,height-50,0xffa8abb3);
  }else{
   int start=page*perPage,end=Math.min(filtered.size(),start+perPage);
   for(int i=start;i<end;i++){
    Entry e=filtered.get(i);int y=83+(i-start)*27;
    c.fill(x,y,x+w,y+24,0xff222429);c.fill(x,y,x+2,y+24,0xffffca38);
    c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(e.name,w-18),x+9,y+3,0xfff0f0f3);
    c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(e.id+" • "+e.version,w-18),x+9,y+14,0xff9fa2ab);
   }
   c.drawTextWithShadow(textRenderer,""+(page+1)+"/"+Math.max(1,(filtered.size()+perPage-1)/perPage)+" • "+filtered.size(),x+100,height-28,0xffb9bbc2);
  }
  super.render(c,mouseX,mouseY,delta);
  if(saveFailed)c.drawTextWithShadow(textRenderer,"Nie udało się zapisać ustawień.",x,height-12,0xffff7979);
 }
 @Override public void close(){save();if(!saveFailed&&client!=null)client.setScreen(parent);}
 @Override public boolean shouldPause(){return parent!=null&&parent.shouldPause();}
}
