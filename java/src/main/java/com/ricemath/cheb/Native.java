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
            throw new UnsatisfiedLinkError(missingMessage(currentPlatform(), file));
        }
    }

    private static SymbolLookup tryPath(Path p) {
        try {
            return SymbolLookup.libraryLookup(p, Arena.global());
        } catch (IllegalArgumentException e) {
            return null;
        }
    }

    /** Gives the platform name of the jar folder, for example {@code linux-x86_64}. */
    static String platform(String osName, String osArch) {
        String os = osName.toLowerCase(Locale.ROOT);
        if (os.startsWith("linux")) {
            os = "linux";
        } else if (os.startsWith("mac") || os.startsWith("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        } else {
            os = os.replace(' ', '-');
        }
        String arch = osArch.toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
            arch = "x86_64";
        } else if (arch.equals("arm64") || arch.equals("aarch64")) {
            arch = "aarch64";
        }
        return os + "-" + arch;
    }

    static String currentPlatform() {
        return platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
    }

    /** Gives the error text for a platform that the jar does not hold. */
    static String missingMessage(String platform, String file) {
        return "Cannot load the C library " + file + " for the platform " + platform
                + ": the jar holds no native/" + platform + "/" + file
                + ". Set the system property " + PROPERTY + " or the environment variable "
                + ENVIRONMENT + " to the path of the file " + file + ".";
    }

    private static SymbolLookup tryPacked(String file) {
        String resource = "/native/" + currentPlatform() + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-cheb-");
            Path tmp = dir.resolve(file);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try {
                    Files.deleteIfExists(tmp);
                    Files.deleteIfExists(dir);
                } catch (IOException e) {
                    tmp.toFile().deleteOnExit();
                    dir.toFile().deleteOnExit();
                }
            }));
            Files.copy(in, tmp, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            return tryPath(tmp);
        } catch (IOException e) {
            return null;
        }
    }
}
