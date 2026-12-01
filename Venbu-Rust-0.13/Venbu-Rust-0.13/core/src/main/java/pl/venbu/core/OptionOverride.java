package pl.venbu.core;

import net.minecraft.client.option.SimpleOption;
import java.util.Objects;

/** A reversible override; a manual or third-party change takes priority until recovery. */
public final class OptionOverride<T>{
 private boolean engaged,blocked;
 private T original,applied;
 public boolean engaged(){return engaged;}

 public void apply(SimpleOption<T> option,boolean enable,T value){
  T current=option.getValue();
  if(engaged&&!Objects.equals(current,applied)){
   engaged=false;blocked=true;original=applied=null;
  }
  if(!enable){
   if(engaged)option.setValue(original);
   engaged=blocked=false;original=applied=null;
   return;
  }
  if(engaged||blocked||Objects.equals(current,value))return;
  option.setValue(value);
  T actual=option.getValue();
  if(Objects.equals(current,actual)){
   // A rejected change should not repeatedly invoke expensive option callbacks.
   blocked=true;
   return;
  }
  original=current;applied=actual;engaged=true;
 }
}
