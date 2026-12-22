package com.ricemath.cheb;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Helpers of the test programs: the tab separated files of tests/fixtures and the checks. */
final class Fixtures {
    static final double EPS64 = Math.scalb(1.0, -52);
    static final double EPS32 = Math.scalb(1.0, -23);

    private Fixtures() {
    }

    static List<Map<String, String>> read(String name) throws IOException {
        Path p = Path.of(System.getProperty("cheb.repo", "."), "tests", "fixtures", name + ".tsv");
        List<Map<String, String>> rows = new ArrayList<>();
        String[] head = null;
        for (String line : Files.readAllLines(p)) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] cells = line.split("\t", -1);
            if (head == null) {
                head = cells;
                continue;
            }
            Map<String, String> row = new HashMap<>();
            for (int i = 0; i < head.length; i++) {
                row.put(head[i], cells[i]);
            }
            rows.add(row);
        }
        return rows;
    }

    static double[] list64(String s) {
        String[] parts = s.split(",");
        double[] r = new double[parts.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = Double.parseDouble(parts[i]);
        }
        return r;
    }

    static float[] list32(String s) {
        double[] d = list64(s);
        float[] r = new float[d.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = (float) d[i];
        }
        return r;
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    static void near(double got, double want, double tol, String what) {
        check(Math.abs(got - want) <= tol, what + ": got " + got + ", want " + want + ", tolerance " + tol);
    }

    static void done(String name) {
        System.out.println("PASS " + name);
    }
}
