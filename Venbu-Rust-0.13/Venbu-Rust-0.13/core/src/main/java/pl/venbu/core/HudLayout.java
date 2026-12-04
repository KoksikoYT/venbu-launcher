package pl.venbu.core;

/** Pure layout calculations shared by the HUD and editor. Coordinates are GUI-scaled pixels. */
final class HudLayout {
 static final int[] WIDTH={162,49,74,74,90,66,126,60};
 static final int[] HEIGHT={54,72,17,17,17,39,66,13};
 static final int INVENTORY_ROWS=3,INVENTORY_COLUMNS=9,INVENTORY_START=9;
 static float fitScale(int i,float scale,int sw,int sh){return Math.max(.01f,Math.min(scale,Math.min(sw/(float)WIDTH[i],sh/(float)HEIGHT[i])));}
 static int width(int i,float scale){return (int)Math.ceil(WIDTH[i]*scale);}
 static int height(int i,float scale){return (int)Math.ceil(HEIGHT[i]*scale);}
 private static int clamp(int n,int max){return Math.max(0,Math.min(n,Math.max(0,max)));}
 static int x(int i,int screen,float scale,boolean anchored,double position){
  int size=width(i,scale);
  if(!anchored)return clamp((int)Math.round(position*Math.max(0,screen-size)),screen-size);
  return clamp(switch(i){case 0->(screen-size)/2;case 1->screen/2+94;case 3->68;case 4->132;case 6->screen-size-5;default->5;},screen-size);
 }
 static int y(int i,int screen,float scale,boolean anchored,double position){
  int size=height(i,scale);
  if(!anchored)return clamp(position<0?screen-48-size:(int)Math.round(position*Math.max(0,screen-size)),screen-size);
  return clamp(switch(i){case 0->screen-45-size;case 1->screen-3-size;case 5->23;case 7->screen-size-5;default->5;},screen-size);
 }
 static double normalized(double position,int extent,int size){
  return Math.max(0,Math.min(1,position/Math.max(1,extent-size)));
 }
}
