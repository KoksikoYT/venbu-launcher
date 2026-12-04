package pl.venbu.core;
public final class HudLayoutTest {
 private static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
 public static void main(String[] args){
  require(HudLayout.INVENTORY_ROWS*HudLayout.INVENTORY_COLUMNS==27,"27 inventory slots");
  require(HudLayout.INVENTORY_START+27==36,"no hotbar duplication");
  require(HudLayout.WIDTH[0]==9*18&&HudLayout.HEIGHT[0]==3*18,"3x9 geometry");
  require(HudLayout.HEIGHT[1]==4*18,"vertical armor");
  for(int w:new int[]{320,427,640,854,1280,1920}){
   int h=w*9/16;
   int iw=HudLayout.width(0,.72f),ih=HudLayout.height(0,.72f);
   require(Math.abs(HudLayout.x(0,w,.72f,true,.5)+iw/2-w/2)<=1,"inventory centered");
   require(HudLayout.y(0,h,.72f,true,.5)+ih==h-45,"inventory above health bar");
   require(HudLayout.x(1,w,.8f,true,.5)==w/2+94,"armor adjacent to hotbar");
   require(HudLayout.y(1,h,.8f,true,.5)+HudLayout.height(1,.8f)==h-3,"armor bottom aligned");
   require(HudLayout.x(7,w,.85f,true,.5)==5,"logo left");
   require(HudLayout.y(7,h,.85f,true,.5)+HudLayout.height(7,.85f)==h-5,"logo bottom");
   for(int i=0;i<8;i++){
    for(float scale:new float[]{.5f,.8f,1f,2f}){
     scale=HudLayout.fitScale(i,scale,w,h);
     int x=HudLayout.x(i,w,scale,false,.5),y=HudLayout.y(i,h,scale,false,.5);
     require(x>=0&&y>=0&&x+HudLayout.width(i,scale)<=w&&y+HudLayout.height(i,scale)<=h,"normalized bounds");
    }
   }
  }
  require(HudLayout.normalized(-10,300,30)==0,"clamp left");
  require(HudLayout.normalized(500,300,30)==1,"clamp right");
  System.out.println("HUD_LAYOUT_OK");
 }
}
