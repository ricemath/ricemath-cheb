package com.ricemath.cheb;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of capi/include/ricemath_cheb.h. Each one needs a Java method, or an entry
 * in the exception list of java/README.md (a line with the C name in backticks after "Not in Java:").
 */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder sb = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            sb.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return sb.toString();
    }

    public static void main(String[] args) throws Exception {
        Path root = Path.of(System.getProperty("cheb.repo", "."));
        String header = Files.readString(root.resolve("capi/include/ricemath_cheb.h"));
        String readme = Files.readString(root.resolve("java/README.md"));
        Matcher m = Pattern.compile("^(?:int32_t|const char \\*) (rm_cheb_\\w+)\\(", Pattern.MULTILINE).matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (m.find()) {
            count++;
            String c = m.group(1);
            String base = c.substring("rm_cheb_".length());
            if (base.endsWith("_f32")) {
                base = base.substring(0, base.length() - 4);
            }
            String name = camel(base);
            boolean has = false;
            for (Method me : Cheb.class.getDeclaredMethods()) {
                if (me.getName().equals(name) && Modifier.isPublic(me.getModifiers())) {
                    has = true;
                }
            }
            if (c.endsWith("_f32")) {
                boolean floatForm = false;
                for (Method me : Cheb.class.getDeclaredMethods()) {
                    if (me.getName().equals(name) && java.util.Arrays.asList(me.getParameterTypes()).stream()
                            .anyMatch(t -> t == float[].class || t == float.class || t == IntervalF32.class
                                    || t == FloatUnaryOperator.class)) {
                        floatForm = true;
                    }
                }
                has = has && floatForm;
            }
            boolean listed = readme.contains("Not in Java: `" + c + "`") || readme.contains("- `" + c + "`:");
            if (!has && !listed) {
                missing.add(c);
            }
        }
        if (count < 70) {
            throw new AssertionError("the header scan found only " + count + " functions");
        }
        if (!missing.isEmpty()) {
            throw new AssertionError("no Java method and no entry in java/README.md for " + missing);
        }
        System.out.println("PASS CoverageTest functions=" + count);
    }
}
