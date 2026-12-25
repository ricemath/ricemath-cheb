package com.ricemath.cheb;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.StructLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.DoubleUnaryOperator;

/**
 * The memory of one call: a confined arena, the error detail, and the copy back of the output
 * arrays. A frame belongs to one thread and closes at the end of the call.
 */
@SuppressWarnings("restricted")
final class Frame implements AutoCloseable {
    /** One argument of a C call: its layout and its value. */
    record Arg(MemoryLayout layout, Object value) {
    }

    private static final StructLayout SLICE = MemoryLayout.structLayout(ADDRESS, JAVA_LONG);
    private static final StructLayout IV64 = MemoryLayout.structLayout(JAVA_DOUBLE, JAVA_DOUBLE);
    private static final StructLayout IV32 = MemoryLayout.structLayout(JAVA_FLOAT, JAVA_FLOAT);
    private static final long DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private final Arena arena = Arena.ofConfined();
    private final MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
    private final List<Runnable> copyBack = new ArrayList<>();
    private Throwable thrown;

    @Override
    public void close() {
        arena.close();
    }

    private Arg sliceStruct(MemorySegment data, long len) {
        MemorySegment s = arena.allocate(SLICE);
        s.set(ADDRESS, 0, len == 0 ? MemorySegment.NULL : data);
        s.set(JAVA_LONG, 8, len);
        return new Arg(SLICE, s);
    }

    Arg slice(double[] a) {
        Objects.requireNonNull(a, "array");
        MemorySegment d = arena.allocate(8L * a.length, 8);
        MemorySegment.copy(a, 0, d, JAVA_DOUBLE, 0, a.length);
        return sliceStruct(d, a.length);
    }

    Arg slice(float[] a) {
        Objects.requireNonNull(a, "array");
        MemorySegment d = arena.allocate(4L * a.length, 4);
        MemorySegment.copy(a, 0, d, JAVA_FLOAT, 0, a.length);
        return sliceStruct(d, a.length);
    }

    Arg sliceMut(double[] a) {
        Arg arg = slice(a);
        MemorySegment d = ((MemorySegment) arg.value()).get(ADDRESS, 0).reinterpret(8L * a.length);
        copyBack.add(() -> MemorySegment.copy(d, JAVA_DOUBLE, 0, a, 0, a.length));
        return arg;
    }

    Arg sliceMut(float[] a) {
        Arg arg = slice(a);
        MemorySegment d = ((MemorySegment) arg.value()).get(ADDRESS, 0).reinterpret(4L * a.length);
        copyBack.add(() -> MemorySegment.copy(d, JAVA_FLOAT, 0, a, 0, a.length));
        return arg;
    }

    Arg interval(Interval v) {
        Objects.requireNonNull(v, "interval");
        MemorySegment s = arena.allocate(IV64);
        s.set(JAVA_DOUBLE, 0, v.a());
        s.set(JAVA_DOUBLE, 8, v.b());
        return new Arg(IV64, s);
    }

    Arg interval(IntervalF32 v) {
        Objects.requireNonNull(v, "interval");
        MemorySegment s = arena.allocate(IV32);
        s.set(JAVA_FLOAT, 0, v.a());
        s.set(JAVA_FLOAT, 4, v.b());
        return new Arg(IV32, s);
    }

    Arg value(double v) {
        return new Arg(JAVA_DOUBLE, v);
    }

    Arg value(float v) {
        return new Arg(JAVA_FLOAT, v);
    }

    Arg size(long v) {
        return new Arg(JAVA_LONG, v);
    }

    Arg nullPointer() {
        return new Arg(ADDRESS, MemorySegment.NULL);
    }

    Arg outDouble() {
        return new Arg(ADDRESS, arena.allocate(8, 8));
    }

    Arg outFloat() {
        return new Arg(ADDRESS, arena.allocate(4, 4));
    }

    Arg outSize() {
        return new Arg(ADDRESS, arena.allocate(8, 8));
    }

    Arg outResult() {
        return new Arg(ADDRESS, arena.allocate(32, 8));
    }

    MinimaxResult readResult(Arg a) {
        MemorySegment s = (MemorySegment) a.value();
        return new MinimaxResult(s.get(JAVA_DOUBLE, 0), s.get(JAVA_DOUBLE, 8), s.get(JAVA_LONG, 16), s.get(JAVA_INT, 24));
    }

    MinimaxResultF32 readResultF32(Arg a) {
        MemorySegment s = (MemorySegment) a.value();
        return new MinimaxResultF32(s.get(JAVA_FLOAT, 0), s.get(JAVA_FLOAT, 4), s.get(JAVA_LONG, 8), s.get(JAVA_INT, 16));
    }

    double readDouble(Arg a) {
        return ((MemorySegment) a.value()).get(JAVA_DOUBLE, 0);
    }

    float readFloat(Arg a) {
        return ((MemorySegment) a.value()).get(JAVA_FLOAT, 0);
    }

    int readSize(Arg a) {
        return Math.toIntExact(((MemorySegment) a.value()).get(JAVA_LONG, 0));
    }

    Arg callback(DoubleUnaryOperator op) {
        Objects.requireNonNull(op, "f");
        MethodHandle target = bind("up64", MethodType.methodType(double.class, DoubleUnaryOperator.class,
                double.class, MemorySegment.class), op);
        return new Arg(ADDRESS, LINKER.upcallStub(target,
                FunctionDescriptor.of(JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS), arena));
    }

    Arg callbackF32(FloatUnaryOperator op) {
        Objects.requireNonNull(op, "f");
        MethodHandle target = bind("up32", MethodType.methodType(float.class, FloatUnaryOperator.class,
                float.class, MemorySegment.class), op);
        return new Arg(ADDRESS, LINKER.upcallStub(target,
                FunctionDescriptor.of(JAVA_FLOAT, JAVA_FLOAT, ADDRESS), arena));
    }

    private MethodHandle bind(String name, MethodType type, Object op) {
        try {
            return MethodHandles.insertArguments(
                    MethodHandles.lookup().findVirtual(Frame.class, name, type).bindTo(this), 0, op);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    // The callback of a C routine: an exception must not cross the C frame. Keep the first one,
    // give NaN so that the C routine stops, and throw the exception again after the call.
    @SuppressWarnings("unused")
    private double up64(DoubleUnaryOperator op, double t, MemorySegment ctx) {
        if (thrown != null) {
            return Double.NaN;
        }
        try {
            return op.applyAsDouble(t);
        } catch (Throwable e) {
            thrown = e;
            return Double.NaN;
        }
    }

    @SuppressWarnings("unused")
    private float up32(FloatUnaryOperator op, float t, MemorySegment ctx) {
        if (thrown != null) {
            return Float.NaN;
        }
        try {
            return op.applyAsFloat(t);
        } catch (Throwable e) {
            thrown = e;
            return Float.NaN;
        }
    }

    /** Calls a C function. The error detail is the last argument; it is added here. */
    void call(String name, Arg... args) {
        List<Object> values = new ArrayList<>(args.length + 1);
        MemoryLayout[] layouts = new MemoryLayout[args.length + 1];
        for (int i = 0; i < args.length; i++) {
            values.add(args[i].value());
            layouts[i] = args[i].layout();
        }
        values.add(detail);
        layouts[args.length] = ADDRESS;
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> LINKER.downcallHandle(
                Native.lookup().find(n).orElseThrow(() -> new UnsatisfiedLinkError("Symbol not found: " + n)),
                FunctionDescriptor.of(JAVA_INT, layouts)));
        int status;
        try {
            status = (int) h.invokeWithArguments(values);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
        if (thrown != null) {
            Throwable t = thrown;
            if (t instanceof RuntimeException r) {
                throw r;
            }
            if (t instanceof Error e) {
                throw e;
            }
            throw new IllegalStateException(t);
        }
        if (status != 0) {
            throw decode(status);
        }
        copyBack.forEach(Runnable::run);
    }

    private ChebException decode(int status) {
        int kind = status & 0xFF;
        int position = (status >> 8) - 1;
        int set = detail.get(JAVA_INT, 4);
        return new ChebException(ErrorKind.of(kind), position, detail.getString(48), detail.getString(80), set,
                detail.get(JAVA_LONG, 8), detail.get(JAVA_LONG, 16), detail.get(JAVA_LONG, 24),
                detail.get(JAVA_DOUBLE, 32), detail.get(JAVA_DOUBLE, 40));
    }
}
