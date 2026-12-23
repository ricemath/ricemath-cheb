package com.ricemath.cheb;

/** Loader naming: platform folders and the error for a platform that the jar does not hold. */
public final class NativeTest {
    private NativeTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        check(Native.platform("Linux", "amd64").equals("linux-x86_64"), "linux x86_64");
        check(Native.platform("Linux", "aarch64").equals("linux-aarch64"), "linux aarch64");
        check(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos aarch64");
        check(Native.platform("Mac OS X", "x86_64").equals("macos-x86_64"), "macos x86_64");
        check(Native.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows x86_64");
        String m = Native.missingMessage("plan9-mips", Native.fileName());
        check(m.contains("plan9-mips"), "message names the platform");
        check(m.contains(Native.PROPERTY), "message names the property");
        if ("Plan9".equals(System.getProperty("os.name"))) {
            try {
                Native.lookup();
                throw new AssertionError("the loader found a library on Plan9");
            } catch (UnsatisfiedLinkError e) {
                String text = String.valueOf(e.getMessage());
                check(text.contains("plan9-mips"), "loader error names the platform: " + text);
                check(text.contains(Native.PROPERTY), "loader error names the property: " + text);
            }
        }
        System.out.println("NativeTest ok");
    }
}
