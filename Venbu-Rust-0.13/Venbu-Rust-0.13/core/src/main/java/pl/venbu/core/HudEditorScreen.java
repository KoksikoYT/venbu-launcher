package pl.venbu.core;

import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.client.gui.widget.SliderWidget;
import net.minecraft.client.gui.widget.TextFieldWidget;
import net.minecraft.text.Text;
import java.util.Locale;

/** Shared editor. Each module owns its own settings; moving one never moves others. */
final class HudEditorScreen extends Screen {
 private final Screen parent;
 private int selected,drag=-1;
 private double offsetX,offsetY;
 private boolean panel=true,right=false,dirty=false,saveError=false,appearance=false;
 private int px,py,pw,ph;
 private TextFieldWidget accent,background;
 HudEditorScreen(Screen parent){this(parent,0);}
 HudEditorScreen(Screen parent,int index){super(Text.literal("Venbu HUD Editor"));this.parent=parent;selected=Math.max(0,Math.min(HudSettings.KEYS.length-1,index));}
 private HudSettings.Widget current(){return HudSettings.widget(HudSettings.get(client),selected);}
 private void changed(){dirty=true;saveError=false;}
 private void rebuild(){clearChildren();init();}
 private void select(int i){selected=Math.floorMod(i,HudSettings.KEYS.length);drag=-1;rebuild();}
 private void button(String text,int x,int y,int w,int h,ButtonWidget.PressAction action){
  addDrawableChild(ButtonWidget.builder(Text.literal(text),action).dimensions(x,y,w,h).build());
 }
 private String hex(int value){return String.format(Locale.ROOT,"%06X",value&0xffffff);}
 private boolean validHex(String value){return value!=null&&value.matches("(?i)[0-9a-f]{6}");}
 @Override protected void init(){
  pw=Math.min(158,Math.max(112,width/3));
  ph=height<230?142:202;
  px=right?width-pw-5:5;py=Math.max(28,(height-ph)/2);
  int tx=Math.max(3,(width-196)/2);
  button(panel?"Ukryj panel":"Ustawienia",tx,4,73,20,b->{panel=!panel;rebuild();});
  button(right?"Panel ←":"Panel →",tx+76,4,60,20,b->{right=!right;rebuild();});
  button("Zapisz",tx+139,4,57,20,b->close());
  if(!panel)return;
  var w=current();int x=px+7,cw=pw-14,y=py+7;
  button("‹",x,y,19,18,b->select(selected-1));
  button("›",x+cw-19,y,19,18,b->select(selected+1));y+=21;
  boolean compact=height<230;
  if(compact){button(appearance?"Wygląd ›":"Układ ›",x,y,cw,18,b->{appearance=!appearance;rebuild();});y+=21;}
  if(!compact||!appearance){
   button(w.enabled?"Włączony":"Wyłączony",x,y,cw,18,b->{w.enabled=!w.enabled;changed();rebuild();});y+=21;
   addDrawableChild(new SliderWidget(x,y,cw,19,Text.literal("Rozmiar: "+Math.round(w.scale*100)+"%"),(w.scale-.5)/1.5){
    @Override protected void updateMessage(){setMessage(Text.literal("Rozmiar: "+Math.round(.5*100+value*150)+"%"));}
    @Override protected void applyValue(){current().scale=(float)(.5+value*1.5);changed();}
   });y+=22;
  }
  if(!compact||appearance){
   addDrawableChild(new SliderWidget(x,y,cw,19,Text.literal("Tło: "+Math.round(w.opacity*100)+"%"),w.opacity){
    @Override protected void updateMessage(){setMessage(Text.literal("Tło: "+Math.round(value*100)+"%"));}
    @Override protected void applyValue(){current().opacity=(float)value;changed();}
   });y+=22;
   accent=new TextFieldWidget(textRenderer,x+cw-55,y,55,18,Text.literal("Kolor tekstu"));accent.setMaxLength(6);accent.setText(hex(w.color));
   accent.setChangedListener(v->{if(validHex(v)){w.color=0xff000000|Integer.parseInt(v,16);changed();}});addDrawableChild(accent);y+=21;
   background=new TextFieldWidget(textRenderer,x+cw-55,y,55,18,Text.literal("Kolor tła"));background.setMaxLength(6);background.setText(hex(w.backgroundColor));
   background.setChangedListener(v->{if(validHex(v)){w.backgroundColor=0xff000000|Integer.parseInt(v,16);changed();}});addDrawableChild(background);y+=21;
   if(compact){
    int half=(cw-3)/2;
    button(w.details?"Dane ✓":"Dane ×",x,y,half,18,b->{w.details=!w.details;changed();rebuild();});
    button(w.outlines?"Obrys ✓":"Obrys ×",x+half+3,y,cw-half-3,18,b->{w.outlines=!w.outlines;changed();rebuild();});
   }else{
    button("Szczegóły: "+(w.details?"TAK":"NIE"),x,y,cw,18,b->{w.details=!w.details;changed();rebuild();});y+=21;
    button("Obrys: "+(w.outlines?"TAK":"NIE"),x,y,cw,18,b->{w.outlines=!w.outlines;changed();rebuild();});y+=21;
   }
  }
  if(!compact||!appearance)button("Reset modułu",x,y,cw,18,b->{boolean enabled=w.enabled;HudSettings.resetWidget(client,selected);current().enabled=enabled;changed();rebuild();});

 }
 @Override public void render(DrawContext c,int mx,int my,float delta){
  c.fill(0,0,width,height,0x15101113);
  VenbuHud.render(c,client,width,height,true);
  var profile=HudSettings.get(client);
  for(int i=0;i<HudSettings.KEYS.length;i++){
   var w=HudSettings.widget(profile,i);if(!w.enabled&&i!=selected)continue;
   int x=HudSettings.x(w,i,width,height),y=HudSettings.y(w,i,width,height),a=HudSettings.scaledWidth(w,i,width,height),b=HudSettings.scaledHeight(w,i,width,height);
   int color=i==selected?0xffffca38:0x70eeeeee;
   c.fill(x-1,y-1,x+a+1,y,color);c.fill(x-1,y+b,x+a+1,y+b+1,color);
   c.fill(x-1,y,x,y+b,color);c.fill(x+a,y,x+a+1,y+b,color);
   if(i==selected){c.fill(x-2,y-2,x+2,y+2,color);c.fill(x+a-2,y+b-2,x+a+2,y+b+2,color);
    if(!w.enabled)c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(HudSettings.NAMES[i]+" (OFF)",a),x,y+2,color);
   }
  }
  if(panel){
   c.fill(px,py,px+pw,Math.min(height,py+ph),0xe8101114);
   c.fill(px,py,px+pw,py+1,0xffffca38);
   String name=textRenderer.trimToWidth(HudSettings.NAMES[selected],Math.max(0,pw-58));
   c.drawCenteredTextWithShadow(textRenderer,name,px+pw/2,py+12,0xffffca38);
   if(height>=230||appearance){int labelY=height<230?py+74:py+96;
    c.drawTextWithShadow(textRenderer,"Kolor",px+7,labelY,0xffeeeeee);
    c.drawTextWithShadow(textRenderer,"Tło",px+7,labelY+21,0xffeeeeee);
   }
  }
  super.render(c,mx,my,delta);
  var w=current();
  if(!panel)c.drawCenteredTextWithShadow(textRenderer,HudSettings.NAMES[selected]+" · "+HudSettings.x(w,selected,width,height)+", "+HudSettings.y(w,selected,width,height),width/2,27,0xffffca38);
  if(saveError)c.drawCenteredTextWithShadow(textRenderer,"Nie udało się zapisać ustawień.",width/2,height-12,0xffff7777);
  else if(dirty)c.drawCenteredTextWithShadow(textRenderer,"Niezapisane zmiany",width/2,height-12,0xffeeeeee);
 }
 @Override public boolean mouseClicked(double x,double y,int button){
  if(super.mouseClicked(x,y,button))return true;
  if(button!=0)return false;
  if(panel&&x>=px&&x<px+pw&&y>=py&&y<py+ph)return true;
  var p=HudSettings.get(client);
  for(int pass=0;pass<HudSettings.KEYS.length+1;pass++){
   int i=pass==0?selected:HudSettings.KEYS.length-pass;
   var w=HudSettings.widget(p,i);if(!w.enabled&&i!=selected)continue;
   int wx=HudSettings.x(w,i,width,height),wy=HudSettings.y(w,i,width,height);
   if(x>=wx&&y>=wy&&x<=wx+HudSettings.scaledWidth(w,i,width,height)&&y<=wy+HudSettings.scaledHeight(w,i,width,height)){
    boolean change=i!=selected;selected=drag=i;offsetX=x-wx;offsetY=y-wy;
    if(change&&panel)rebuild();
    return true;
   }
  }
  return false;
 }
 @Override public boolean mouseDragged(double x,double y,int button,double dx,double dy){
  if(drag<0||button!=0)return super.mouseDragged(x,y,button,dx,dy);
  HudSettings.move(current(),drag,width,height,x-offsetX,y-offsetY);changed();return true;
 }
 @Override public boolean mouseReleased(double x,double y,int button){
  if(drag>=0&&button==0){drag=-1;return true;}return super.mouseReleased(x,y,button);
 }
 @Override public void close(){
  if(HudSettings.save()){dirty=false;saveError=false;if(client!=null)client.setScreen(parent);}
  else saveError=true;
 }
 @Override public boolean shouldPause(){return parent!=null&&parent.shouldPause();}
}
