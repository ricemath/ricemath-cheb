package com.ricemath.cheb;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

/** Finds and loads the C library. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.cheb.lib";
    static final String ENVIRONMENT = "RICEMATH_CHEB_LIB";
    private static final String NAME = "ricemath_cheb_capi";

    private Native() {
    }

    /** Holds the lookup, so the library loads once and on first use. */
    private static final class Holder {
        static final SymbolLookup LOOKUP = load();
    }

    static SymbolLookup lookup() {
        return Holder.LOOKUP;
    }

    static String fileName() {
        return System.mapLibraryName(NAME);
    }

    private static SymbolLookup load() {
        String file = fileName();
        String prop = System.getProperty(PROPERTY);
        if (prop != null && !prop.isEmpty()) {
            SymbolLookup l = tryPath(Path.of(prop));
            if (l != null) {
                return l;
            }
        }
        String env = System.getenv(ENVIRONMENT);
        if (env != null && !env.isEmpty()) {
            SymbolLookup l = tryPath(Path.of(env));
            if (l != null) {
                return l;
            }
        }
        SymbolLookup packed = tryPacked(file);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("Cannot load the C library " + file
                    + ". Set the system property " + PROPERTY + " or the environment variable "
                    + ENVIRONMENT + " to the path of the file " + file + ".");
        }
    }

    private static SymbolLookup tryPath(Path p) {
        try {
            return SymbolLookup.libraryLookup(p, Arena.global());
        } catch (IllegalArgumentException e) {
            return null;
        }
    }

    private static SymbolLookup tryPacked(String file) {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(' ', '-');
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String resource = "/com/ricemath/cheb/native/" + os + "-" + arch + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path tmp = Files.createTempFile("ricemath-cheb-", "-" + file);
            tmp.toFile().deleteOnExit();
            Files.copy(in, tmp, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            return tryPath(tmp);
        } catch (IOException e) {
            return null;
        }
    }
}
