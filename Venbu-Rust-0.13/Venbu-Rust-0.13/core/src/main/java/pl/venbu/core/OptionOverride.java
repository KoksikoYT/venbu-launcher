package pl.venbu.core;
import net.minecraft.client.option.SimpleOption;
import java.util.Objects;
public final class OptionOverride<T>{
 public boolean engaged;
 private boolean blocked;
 private T original,applied;
 public void apply(SimpleOption<T> option,boolean enable,T value){
  if(engaged&&!Objects.equals(option.getValue(),applied)){engaged=false;blocked=true;}
  if(!enable){if(engaged)option.setValue(original);engaged=false;blocked=false;return;}
  if(!engaged&&!blocked&&!Objects.equals(option.getValue(),value)){original=option.getValue();option.setValue(value);applied=option.getValue();engaged=true;}
 }
}
