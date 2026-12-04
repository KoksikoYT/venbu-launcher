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

/** Read-only loaded mod library; no gameplay HUD or HUD configuration. */
public final class VenbuModManagerScreen extends Screen {
 private record Entry(String id,String name,String version){}
 private final Screen parent;
 private List<Entry> loaded,filtered;
 private TextFieldWidget search;
 private int page,perPage=8;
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
 @Override protected void init(){
  int w=Math.max(100,Math.min(560,width-24)),x=(width-w)/2;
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
 private void filter(String raw){
  String q=raw.toLowerCase(Locale.ROOT).trim();
  filtered=q.isEmpty()?loaded:loaded.stream().filter(e->e.name.toLowerCase(Locale.ROOT).contains(q)||e.id.toLowerCase(Locale.ROOT).contains(q)).toList();
  page=0;
 }
 @Override public void render(DrawContext c,int mouseX,int mouseY,float delta){
  c.fill(0,0,width,height,0xee101113);
  int w=Math.max(100,Math.min(560,width-24)),x=(width-w)/2;
  c.drawTextWithShadow(textRenderer,"VENBU / MOD MANAGER",x,11,0xffffca38);
   int start=page*perPage,end=Math.min(filtered.size(),start+perPage);
   for(int i=start;i<end;i++){
    Entry e=filtered.get(i);int y=83+(i-start)*27;
    c.fill(x,y,x+w,y+24,0xff222429);c.fill(x,y,x+2,y+24,0xffffca38);
    c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(e.name,w-18),x+9,y+3,0xfff0f0f3);
    c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(e.id+" • "+e.version,w-18),x+9,y+14,0xff9fa2ab);
   }
   c.drawTextWithShadow(textRenderer,""+(page+1)+"/"+Math.max(1,(filtered.size()+perPage-1)/perPage)+" • "+filtered.size(),x+100,height-28,0xffb9bbc2);
  super.render(c,mouseX,mouseY,delta);
 }
 @Override public void close(){if(client!=null)client.setScreen(parent);}
 @Override public boolean shouldPause(){return parent!=null&&parent.shouldPause();}
}
