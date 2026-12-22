package com.ricemath.cheb;

/** The kind of an error of the C library. */
public enum ErrorKind {
    /** An input is not valid. */
    INVALID_INPUT(1),
    /** An input is too large. */
    TOO_LARGE(2),
    /** Two lengths do not match. */
    LENGTH_MISMATCH(3),
    /** An array is too short. */
    SLICE_TOO_SHORT(4),
    /** An array is empty. */
    EMPTY_SLICE(5),
    /** The calculation did not converge. */
    NO_CONVERGENCE(6),
    /** A pointer is null. */
    NULL_POINTER(7),
    /** The library stopped on an internal panic. */
    PANIC(8),
    /** The library gave a kind that this package does not know. */
    UNKNOWN_ERROR(9);

    private final int code;

    ErrorKind(int code) {
        this.code = code;
    }

    /**
     * Gives the number that the C library uses for this kind.
     *
     * @return the kind number
     */
    public int code() {
        return code;
    }

    static ErrorKind of(int code) {
        for (ErrorKind k : values()) {
            if (k.code == code) {
                return k;
            }
        }
        return UNKNOWN_ERROR;
    }
}
