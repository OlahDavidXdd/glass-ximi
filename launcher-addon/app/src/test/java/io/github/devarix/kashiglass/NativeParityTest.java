package io.github.devarix.kashiglass;

import org.junit.Test;
import static org.junit.Assert.*;

public class NativeParityTest {
    @Test public void nativeMatchesJavaWhenRequired(){
        if(!Boolean.getBoolean("kashiglass.requireNative"))return;
        assertTrue("Host native library did not load",NativeAutoIconPixels.isAvailable());
        java.util.Random random=new java.util.Random(1);
        for(int run=0;run<500;run++){
            int size=1+random.nextInt(48);int[] source=new int[size*size];
            int background=random.nextInt()|0xff000000;
            for(int i=0;i<source.length;i++)source[i]=random.nextInt(3)==0?random.nextInt():background;
            if(run%2==0){source[0]=source[size-1]=source[size*(size-1)]=source[size*size-1]=background;}
            int[] original=source.clone();
            int[] expected=AutoIconPixels.silverJava(source,size);
            int[] actual=NativeAutoIconPixels.silver(source,size);
            assertArrayEquals("size="+size+" run="+run,expected,actual);
            assertArrayEquals(original,source);
        }
    }
}
