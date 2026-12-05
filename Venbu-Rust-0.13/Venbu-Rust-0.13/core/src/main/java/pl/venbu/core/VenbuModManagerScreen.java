package pl.venbu.core;
import java.util.*;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.client.gui.widget.TextFieldWidget;
import net.minecraft.text.Text;
/** In-game mod file library. Changes are applied by the launcher at the next normal launch. */
public final class VenbuModManagerScreen extends Screen {
 private record Entry(String name,String details,PendingMods.Entry file,boolean locked){}
 private final Screen parent;
 private List<Entry> all=List.of(),filtered=List.of();
 private final List<ButtonWidget> buttons=new ArrayList<>();
 private TextFieldWidget search;
 private PendingMods pending;
 private String message="";
 private int page,perPage=8;
 public VenbuModManagerScreen(Screen parent){super(Text.literal("Venbu Mod Manager"));this.parent=parent;}
 private static boolean managed(String id){return Set.of("venbu_core","sodium","lithium","ferritecore","ferrite-core","immediatelyfast","entityculling","modernfix","badoptimizations","moreculling","dynamic_fps","dynamic-fps","enhancedblockentities","ebe","particle_core","particle-core","scalablelux","noisium","threadtweak","embeddium").contains(id.toLowerCase(Locale.ROOT));}
 private void loadLibrary(){
  List<Entry> list=new ArrayList<>();
  var loader=FabricLoader.getInstance();var containers=loader.getAllMods();var byFile=new HashMap<String,List<net.fabricmc.loader.api.ModContainer>>();var shown=new HashSet<String>();
  for(var c:containers){var origin=c.getOrigin();if(origin.getKind()==net.fabricmc.loader.api.metadata.ModOrigin.Kind.PATH){for(var path:origin.getPaths()){if(path.getFileName()!=null)byFile.computeIfAbsent(path.getFileName().toString(),k->new ArrayList<>()).add(c);}}}
  try{pending=new PendingMods(loader.getGameDir());for(var f:pending.list()){
   var mods=byFile.getOrDefault(f.name(),List.of());boolean locked=pending.protectedFile(f)||mods.stream().anyMatch(c->managed(c.getMetadata().getId()));
   String name=mods.isEmpty()?f.name():mods.get(0).getMetadata().getName();String detail=f.name()+" · "+(f.enabled()?"ON disk":"OFF disk");
   for(var c:mods)shown.add(c.getMetadata().getId());list.add(new Entry(name,detail,f,locked));
  }}catch(Exception e){pending=null;message="Cannot read pending changes. Use launcher Tools."; }
  for(var c:containers){var m=c.getMetadata();if(!shown.contains(m.getId()))list.add(new Entry(m.getName(),m.getId()+" · "+m.getVersion().getFriendlyString()+" · loaded",null,true));}
  all=List.copyOf(list);
 }
 @Override protected void init(){
  int w=Math.max(100,Math.min(660,width-24)),x=(width-w)/2;
  loadLibrary();String old=search==null?"":search.getText();perPage=Math.max(1,(height-144)/30);
  search=new TextFieldWidget(textRenderer,x,45,w,20,Text.literal("Search mods"));search.setMaxLength(128);search.setText(old);search.setChangedListener(this::filter);addDrawableChild(search);
  buttons.clear();
  for(int i=0;i<perPage;i++){final int index=i;buttons.add(addDrawableChild(ButtonWidget.builder(Text.literal(""),b->toggle(index)).dimensions(x+w-90,75+i*30,88,22).build()));}
  addDrawableChild(ButtonWidget.builder(Text.literal("<"),b->{if(page>0)page--;}).dimensions(x,height-34,36,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal(">"),b->{if((page+1)*perPage<filtered.size())page++;}).dimensions(x+42,height-34,36,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal("Done"),b->close()).dimensions(x+w-76,height-34,76,20).build());filter(old);
 }
 private void filter(String raw){String q=raw.toLowerCase(Locale.ROOT).trim();filtered=all.stream().filter(e->e.name.toLowerCase(Locale.ROOT).contains(q)||e.details.toLowerCase(Locale.ROOT).contains(q)).toList();page=0;}
 private void toggle(int index){int i=page*perPage+index;if(i>=filtered.size()||pending==null)return;var f=filtered.get(i).file;if(f==null||filtered.get(i).locked)return;try{pending.toggle(f);message="Saved for next normal launch. Current game unchanged.";}catch(Exception e){message="Change not saved. Check launcher Tools.";}}
 @Override public void render(DrawContext c,int mouseX,int mouseY,float delta){
  c.fill(0,0,width,height,0xf0111317);int w=Math.max(100,Math.min(660,width-24)),x=(width-w)/2;
  c.drawTextWithShadow(textRenderer,"Venbu · Mod Manager",x,11,0xffeeeeee);
  c.drawTextWithShadow(textRenderer,"Next launch only · "+(pending==null?0:pending.count())+" pending",x,26,0xffffca38);
  int start=page*perPage;
  for(int n=0;n<perPage;n++){int i=start+n;ButtonWidget b=buttons.get(n);b.visible=i<filtered.size();b.active=false;if(!b.visible)continue;
   Entry e=filtered.get(i);int y=73+n*30;c.fill(x,y,x+w,y+26,0xff20242a);
   c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(e.name,w-108),x+8,y+3,0xfff0f0f3);
   c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(e.details,w-108),x+8,y+15,0xffaeb3be);
   if(e.file!=null&&pending!=null&&!e.locked){b.active=true;boolean want=pending.desired(e.file);b.setMessage(Text.literal(want==e.file.enabled()?(want?"Disable":"Enable"):(want?"ON next":"OFF next")));}
   else{b.setMessage(Text.literal("Read only"));}
  }
  c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(message,w),x,height-50,0xffb7bcc7);
  c.drawTextWithShadow(textRenderer,(page+1)+"/"+Math.max(1,(filtered.size()+perPage-1)/perPage)+" · "+filtered.size(),x+90,height-28,0xffb7bcc7);super.render(c,mouseX,mouseY,delta);
 }
 @Override public void close(){if(client!=null)client.setScreen(parent);}
 @Override public boolean shouldPause(){return parent!=null&&parent.shouldPause();}
}
