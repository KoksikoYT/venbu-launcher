import pl.venbu.core.AdaptivePolicy;
public class PolicyTest {public static void main(String[] args){
 if(AdaptivePolicy.entityScale(.5,2)!=.5 || AdaptivePolicy.entityScale(1,2)!=.85 || AdaptivePolicy.entityScale(1,0)!=1)throw new AssertionError();
 if(AdaptivePolicy.reduceParticles(0)||!AdaptivePolicy.reduceShadows(1))throw new AssertionError();
 if(!AdaptivePolicy.memoryPressure(85,100)||AdaptivePolicy.memoryPressure(84,100)||AdaptivePolicy.memoryPressure(1,0))throw new AssertionError();
 if(AdaptivePolicy.target(0)!=30||AdaptivePolicy.target(999)!=360)throw new AssertionError();
 System.out.println("Policy PASS");}}
