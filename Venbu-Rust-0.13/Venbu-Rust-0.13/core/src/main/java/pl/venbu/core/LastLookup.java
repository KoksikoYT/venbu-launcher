package pl.venbu.core;

/** Single-entry, allocation-free lookup cache. Caller owns lifecycle and thread confinement. */
public final class LastLookup<K,V>{
 private K key;
 private V value;
 public V get(K candidate){return candidate!=null&&candidate==key?value:null;}
 public void put(K key,V value){if(key==null||value==null){clear();return;}this.key=key;this.value=value;}
 public void clear(){key=null;value=null;}
}
