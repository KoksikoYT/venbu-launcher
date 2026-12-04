package pl.venbu.core;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.text.Text;

final class HudEditorScreen extends Screen {
 private final Screen parent;
 private int selected=-1,drag=-1;
 private double offsetX,offsetY;
 private boolean saved=true;
 private static final int[] COLORS={0xffffca38,0xffeeeeee,0xff75e1b5,0xff81b5ff,0xffff7979};
 HudEditorScreen(Screen parent){super(Text.literal("Venbu HUD Editor"));this.parent=parent;}
 @Override protected void init(){
  int x=Math.max(2,width-216);
  addDrawableChild(ButtonWidget.builder(Text.literal("-"),b->scale(-.1f)).dimensions(x,height-24,30,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal("+"),b->scale(.1f)).dimensions(x+34,height-24,30,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal("Kolor"),b->color()).dimensions(x+68,height-24,64,20).build());
  addDrawableChild(ButtonWidget.builder(Text.literal("Zapisz"),b->close()).dimensions(x+136,height-24,76,20).build());
 }
 private void scale(float delta){if(selected<0)return;var w=HudSettings.widget(HudSettings.get(client),selected);w.scale=Math.max(.65f,Math.min(1.75f,w.scale+delta));saved=false;}
 private void color(){if(selected<0)return;var w=HudSettings.widget(HudSettings.get(client),selected);int j=0;while(j<COLORS.length&&w.color!=COLORS[j])j++;w.color=COLORS[(j+1)%COLORS.length];saved=false;}
 @Override public void render(DrawContext c,int mx,int my,float delta){
  c.fill(0,0,width,height,0x40101113);
  VenbuHud.render(c,client,width,height,true);
  if(selected>=0){var w=HudSettings.widget(HudSettings.get(client),selected);int x=HudSettings.x(w,selected,width),y=HudSettings.y(w,selected,height),a=(int)Math.ceil(HudSettings.WIDTH[selected]*w.scale),b=(int)Math.ceil(HudSettings.HEIGHT[selected]*w.scale);
   c.fill(x-1,y-1,x+a+1,y,0xffffca38);c.fill(x-1,y+b,x+a+1,y+b+1,0xffffca38);c.fill(x-1,y,x,y+b,0xffffca38);c.fill(x+a,y,x+a+1,y+b,0xffffca38);
  }
  c.fill(0,height-27,width,height,0xee101113);
  super.render(c,mx,my,delta);
  c.drawTextWithShadow(textRenderer,textRenderer.trimToWidth(selected<0?"Przeciągnij HUD":HudSettings.NAMES[selected],Math.max(0,width-225)),5,height-18,0xffffca38);
  if(!saved)c.drawTextWithShadow(textRenderer,"Niezapisane zmiany",4,height-36,0xffeeeeee);
 }
 @Override public boolean mouseClicked(double x,double y,int button){
  if(super.mouseClicked(x,y,button))return true;
  if(button!=0)return false;
  var p=HudSettings.get(client);
  for(int i=HudSettings.KEYS.length-1;i>=0;i--){
   var w=HudSettings.widget(p,i);if(!w.enabled)continue;int wx=HudSettings.x(w,i,width),wy=HudSettings.y(w,i,height);
   if(x>=wx&&y>=wy&&x<=wx+HudSettings.WIDTH[i]*w.scale&&y<=wy+HudSettings.HEIGHT[i]*w.scale){
    selected=drag=i;offsetX=x-wx;offsetY=y-wy;return true;
   }
  }
  selected=-1;return false;
 }
 @Override public boolean mouseDragged(double x,double y,int button,double dx,double dy){
  if(drag<0||button!=0)return super.mouseDragged(x,y,button,dx,dy);
  var w=HudSettings.widget(HudSettings.get(client),drag);
  w.x=Math.max(0,Math.min(1,(x-offsetX)/Math.max(1,width-HudSettings.WIDTH[drag]*w.scale)));
  w.y=Math.max(0,Math.min(1,(y-offsetY)/Math.max(1,height-HudSettings.HEIGHT[drag]*w.scale)));
  saved=false;return true;
 }
 @Override public boolean mouseReleased(double x,double y,int button){
  if(drag>=0&&button==0){drag=-1;return true;}return super.mouseReleased(x,y,button);
 }
 @Override public void close(){if(HudSettings.save()){saved=true;if(client!=null)client.setScreen(parent);}else{saved=false;}}
 @Override public boolean shouldPause(){return parent.shouldPause();}
}
