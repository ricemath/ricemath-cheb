package com.ricemath.cheb;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Four threads call the methods at the same time; each gets the right result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    public static void main(String[] args) throws Exception {
        ExecutorService pool = Executors.newFixedThreadPool(4);
        try {
            List<Future<Integer>> fs = new ArrayList<>();
            for (int id = 0; id < 4; id++) {
                final int seed = id;
                Callable<Integer> job = () -> {
                    for (int i = 0; i < 300; i++) {
                        double[] c = new double[9];
                        double s = 1.0 + seed;
                        Cheb.fromFn(t -> s * t * t, Interval.unit(), c, new double[64]);
                        double x = (i % 20) / 10.0 - 1.0;
                        Fixtures.near(Cheb.evalSeries(c, x), s * x * x, 1e-13, "thread " + seed);
                        try {
                            Cheb.evalSeries(c, Double.NaN);
                            throw new AssertionError("no exception");
                        } catch (ChebException e) {
                            Fixtures.check(e.kind() == ErrorKind.INVALID_INPUT, "kind in thread " + seed);
                        }
                    }
                    return seed;
                };
                fs.add(pool.submit(job));
            }
            for (Future<Integer> f : fs) {
                f.get();
            }
        } finally {
            pool.shutdown();
        }
        Fixtures.done("ThreadTest");
    }
}
