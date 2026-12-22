package com.ricemath.cheb;

import java.util.OptionalDouble;
import java.util.OptionalInt;
import java.util.OptionalLong;

/** The error that a routine throws when the C library rejects its input. */
public final class ChebException extends RuntimeException {
    /** The version of the serial form. */
    private static final long serialVersionUID = 1L;

    /** The value of kind. */
    private final ErrorKind kind;
    /** The value of argumentPosition. */
    private final int argumentPosition;
    /** The value of field. */
    private final String field;
    /** The value of reason. */
    private final String reason;
    /** The value of set. */
    private final int set;
    /** The value of expected. */
    private final long expected;
    /** The value of found. */
    private final long found;
    /** The value of index. */
    private final long index;
    /** The value of expectedValue. */
    private final double expectedValue;
    /** The value of foundValue. */
    private final double foundValue;

    ChebException(ErrorKind kind, int argumentPosition, String field, String reason, int set,
            long expected, long found, long index, double expectedValue, double foundValue) {
        super(message(kind, argumentPosition, field, reason));
        this.kind = kind;
        this.argumentPosition = argumentPosition;
        this.field = field;
        this.reason = reason;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    private static String message(ErrorKind kind, int position, String field, String reason) {
        StringBuilder sb = new StringBuilder(kind.name());
        if (!field.isEmpty()) {
            sb.append(" at ").append(field);
        }
        if (position >= 0) {
            sb.append(" (argument ").append(position).append(')');
        }
        if (!reason.isEmpty()) {
            sb.append(": ").append(reason);
        }
        return sb.toString();
    }

    /**
     * Gives the kind of the error.
     *
     * @return the error kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the zero-based position of the argument that caused the error.
     *
     * @return the position, or empty when no argument applies
     */
    public OptionalInt argumentPosition() {
        return argumentPosition >= 0 ? OptionalInt.of(argumentPosition) : OptionalInt.empty();
    }

    /**
     * Gives the name of the field that caused the error.
     *
     * @return the field name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason text of the library.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected length or count, when the library gives one.
     *
     * @return the expected number, or empty
     */
    public OptionalLong expected() {
        return (set & 1) != 0 ? OptionalLong.of(expected) : OptionalLong.empty();
    }

    /**
     * Gives the length or count that the library found, when it gives one.
     *
     * @return the found number, or empty
     */
    public OptionalLong found() {
        return (set & 2) != 0 ? OptionalLong.of(found) : OptionalLong.empty();
    }

    /**
     * Gives the index of the bad element, when the library gives one.
     *
     * @return the index, or empty
     */
    public OptionalLong index() {
        return (set & 4) != 0 ? OptionalLong.of(index) : OptionalLong.empty();
    }

    /**
     * Gives the expected value, when the library gives one.
     *
     * @return the expected value, or empty
     */
    public OptionalDouble expectedValue() {
        return (set & 8) != 0 ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
    }

    /**
     * Gives the value that the library found, when it gives one.
     *
     * @return the found value, or empty
     */
    public OptionalDouble foundValue() {
        return (set & 16) != 0 ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
    }
}
