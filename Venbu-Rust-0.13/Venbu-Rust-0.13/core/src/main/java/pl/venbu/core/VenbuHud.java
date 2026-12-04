package pl.venbu.core;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.item.ItemStack;
import net.minecraft.entity.EquipmentSlot;

final class VenbuHud {
 private static final long[] LEFT=new long[64],RIGHT=new long[64];
 private static int leftCursor,rightCursor;
 private static long nextStats;
 private static String fps="FPS: —",ping="Ping: —",cps="CPS: 0 / 0";
 private static String fpsValue="—",pingValue="—",cpsValue="0 / 0";
 private static final String[] PERCENT=new String[101];
 static{for(int i=0;i<PERCENT.length;i++)PERCENT[i]=i+"%";}
 private static final String[] EFFECT_ROWS=new String[5],EFFECT_NAMES=new String[5];
 private static int effectCount,lastStatsMask;
 private static java.lang.ref.WeakReference<Object> lastPlayer=new java.lang.ref.WeakReference<>(null);
 private static int lastFps=-1,lastPing=-2,lastLeft=-1,lastRight=-1;
 private static final EquipmentSlot[] ARMOR={EquipmentSlot.HEAD,EquipmentSlot.CHEST,EquipmentSlot.LEGS,EquipmentSlot.FEET};
 static void click(int button){
  long now=System.nanoTime();
  if(button==0)LEFT[leftCursor++&63]=now;
  else if(button==1)RIGHT[rightCursor++&63]=now;
 }
 private static int count(long[] ring,long now){
  int n=0;for(long t:ring)if(t!=0&&now-t>=0&&now-t<1_000_000_000L)n++;return n;
 }
 static void render(DrawContext c,MinecraftClient mc,int sw,int sh,boolean editing){
  if(!editing&&(mc.player==null||mc.world==null||mc.currentScreen!=null||mc.options.hudHidden))return;
  var profile=HudSettings.get(mc);
  int mask=0;for(int i=0;i<HudSettings.KEYS.length;i++)if(HudSettings.widget(profile,i).enabled)mask|=1<<i;
  if(mask==0)return;
  // No clock reads, latency lookup or click counting unless the relevant
  // widget is enabled. Rebuild strings only on a changed value.
  int statsMask=mask&((1<<2)|(1<<3)|(1<<4)|(1<<6));
  if(statsMask!=0){
   long now=System.nanoTime();
   if(now>=nextStats||statsMask!=lastStatsMask||lastPlayer.get()!=mc.player){
    nextStats=now+250_000_000L;lastStatsMask=statsMask;if(lastPlayer.get()!=mc.player)lastPlayer=new java.lang.ref.WeakReference<>(mc.player);
    if((mask&(1<<2))!=0){int value=mc.getCurrentFps();if(value!=lastFps){lastFps=value;fpsValue=Integer.toString(value);fps="FPS: "+fpsValue;}}
    if((mask&(1<<3))!=0){
     var network=mc.getNetworkHandler();
     var entry=network==null||mc.player==null?null:network.getPlayerListEntry(mc.player.getUuid());
     int value=entry==null?-1:Math.max(0,entry.getLatency());
     if(value!=lastPing){lastPing=value;pingValue=value<0?"—":value+" ms";ping="Ping: "+pingValue;}
    }
    if((mask&(1<<4))!=0){int left=count(LEFT,now),right=count(RIGHT,now);if(left!=lastLeft||right!=lastRight){lastLeft=left;lastRight=right;cpsValue=left+" / "+right;cps="CPS: "+cpsValue;}}
    if((mask&(1<<6))!=0){
     effectCount=0;
     if(mc.player!=null)for(var effect:mc.player.getStatusEffects()){
      if(effectCount>=EFFECT_ROWS.length)break;
      int seconds=Math.max(0,effect.getDuration()/20);
      String duration=effect.isInfinite()?"∞":(seconds/60)+":"+((seconds%60<10?"0":"")+seconds%60);
      EFFECT_NAMES[effectCount]=effect.getEffectType().value().getName().getString();EFFECT_ROWS[effectCount]=EFFECT_NAMES[effectCount]+" "+duration;effectCount++;
     }
    }
   }
  }else lastStatsMask=0;
  for(int i=0;i<HudSettings.KEYS.length;i++){
   var w=HudSettings.widget(profile,i);
   if(!w.enabled)continue;
   int x=HudSettings.x(w,i,sw,sh),y=HudSettings.y(w,i,sw,sh);
   var matrices=c.getMatrices();matrices.push();
   try{
    matrices.translate(x,y,0);float scale=HudSettings.renderScale(w,i,sw,sh);matrices.scale(scale,scale,1);
    draw(c,mc,w,i,editing);
   }finally{matrices.pop();}
  }
 }
 private static int background(HudSettings.Widget w){return ((int)(w.opacity*255+.5f)<<24)|(w.backgroundColor&0xffffff);}
 private static void box(DrawContext c,int width,int height,HudSettings.Widget w){
  if(w.opacity>0)c.fill(0,0,width,height,background(w));
  if(w.outlines&&w.opacity>0)c.fill(0,0,1,height,(Math.min(160,(int)(w.opacity*510))<<24)|(w.color&0xffffff));
 }
 private static void text(DrawContext c,MinecraftClient mc,String text,int x,int y,int width,int color){
  c.drawTextWithShadow(mc.textRenderer,mc.textRenderer.getWidth(text)<=width?text:mc.textRenderer.trimToWidth(text,Math.max(0,width)),x,y,color);
 }
 private static void item(DrawContext c,MinecraftClient mc,ItemStack stack,int x,int y,boolean details){
  if(stack.isEmpty())return;
  c.drawItem(stack,x,y);
  if(details)c.drawStackOverlay(mc.textRenderer,stack,x,y);
 }
 private static void draw(DrawContext c,MinecraftClient mc,HudSettings.Widget w,int i,boolean editing){
  int width=HudSettings.WIDTH[i],height=HudSettings.HEIGHT[i];
  if(i==0){
   // Exactly three rows of nine main inventory slots. No duplicate hotbar,
   // no inventory screen, no opaque panel or slot fill at default opacity.
   box(c,width,height,w);
   for(int slot=0;slot<HudLayout.INVENTORY_ROWS*HudLayout.INVENTORY_COLUMNS;slot++){
    int x=(slot%HudLayout.INVENTORY_COLUMNS)*18,y=(slot/HudLayout.INVENTORY_COLUMNS)*18;
    if(w.outlines){int line=0x38ffffff;c.fill(x,y,x+17,y+1,line);c.fill(x,y+16,x+17,y+17,line);c.fill(x,y+1,x+1,y+16,line);c.fill(x+16,y+1,x+17,y+16,line);}
    if(mc.player!=null)item(c,mc,mc.player.getInventory().getStack(slot+HudLayout.INVENTORY_START),x+1,y+1,w.details);
   }
   if(editing&&mc.player==null)text(c,mc,"Inventory HUD",5,22,width-10,w.color);
  }else if(i==1){
   box(c,width,height,w);
   for(int j=0;j<4;j++){
    int y=j*18;
    if(mc.player==null){if(editing)text(c,mc,new String[]{"Helm","Klata","Nogi","Buty"}[j],4,y+5,width-5,w.color);continue;}
    var stack=mc.player.getEquippedStack(ARMOR[j]);item(c,mc,stack,2,y+1,false);
    if(w.details&&!stack.isEmpty()&&stack.isDamageable()){
     int percent=Math.max(0,(int)(100L*(stack.getMaxDamage()-stack.getDamage())/Math.max(1,stack.getMaxDamage())));
     text(c,mc,PERCENT[Math.min(100,percent)],20,y+5,width-21,percent<20?0xffff6969:w.color);
    }
   }
  }else if(i>=2&&i<=4){
   box(c,width,height,w);String label=w.details?(i==2?fps:i==3?ping:cps):(i==2?fpsValue:i==3?pingValue:cpsValue);
   text(c,mc,label,4,4,width-6,w.color);
  }else if(i==5){
   key(c,mc,"W",22,0,mc.options.forwardKey.isPressed(),w);
   key(c,mc,"A",0,20,mc.options.leftKey.isPressed(),w);
   key(c,mc,"S",22,20,mc.options.backKey.isPressed(),w);
   key(c,mc,"D",44,20,mc.options.rightKey.isPressed(),w);
  }else if(i==6){
   if(effectCount==0&&!editing)return;
   box(c,width,height,w);
   for(int row=0;row<effectCount;row++)text(c,mc,w.details?EFFECT_ROWS[row]:EFFECT_NAMES[row],4,3+row*12,width-7,w.color);
   if(effectCount==0&&editing)text(c,mc,"Potion HUD",4,4,width-7,w.color);
  }else if(i==7){
   box(c,width,height,w);
   // Original, compact text mark; not an image texture or extra render pass.
   for(int step=0;step<7;step++){int y=2+step;c.fill(1+step/2,y,3+step/2,y+1,w.color);c.fill(10-step/2,y,12-step/2,y+1,w.color);}
   if(w.details)text(c,mc,"VENBU",12,2,width-13,0xffeeeeee);
  }
 }
 private static void key(DrawContext c,MinecraftClient mc,String s,int x,int y,boolean down,HudSettings.Widget w){
  if(down||w.opacity>0)c.fill(x,y,x+20,y+19,down?w.color:background(w));
  if(w.outlines)c.fill(x,y+18,x+20,y+19,down?w.color:0x38ffffff);
  if(w.details)c.drawTextWithShadow(mc.textRenderer,s,x+7,y+5,down?0xff121315:w.color);
 }
}
