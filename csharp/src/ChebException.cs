using System.Text;

namespace RiceMath.Cheb;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>A length or an order is above the limit.</summary>
    TooLarge = 2,

    /// <summary>Two lengths differ that must be equal.</summary>
    LengthMismatch = 3,

    /// <summary>A span is shorter than the call needs.</summary>
    SliceTooShort = 4,

    /// <summary>A span is empty and must not be.</summary>
    EmptySlice = 5,

    /// <summary>The method did not reach the tolerance.</summary>
    NoConvergence = 6,

    /// <summary>The library got a null pointer.</summary>
    NullPointer = 7,

    /// <summary>The library stopped on an internal fault.</summary>
    Panic = 8,

    /// <summary>The library gave a kind that this package does not know.</summary>
    UnknownError = 9,
}

/// <summary>The exception that a method throws when the C library rejects the input.</summary>
public sealed class ChebException : Exception
{
    private const uint HasExpected = 1;
    private const uint HasFound = 2;
    private const uint HasIndex = 4;
    private const uint HasExpectedValue = 8;
    private const uint HasFoundValue = 16;

    internal ChebException(ErrorKind kind, int? argumentPosition, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, argumentPosition, field, reason))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the argument at fault, when one applies.</summary>
    public int? ArgumentPosition { get; }

    /// <summary>Gets the name of the field at fault, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets a short text of the library, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count that the library found, when it gives one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index at fault, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected number, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the number that the library found, when it gives one.</summary>
    public double? FoundValue { get; }

    internal static unsafe void ThrowIfFailed(int status, in Detail detail)
    {
        if (status == 0)
        {
            return;
        }

        int k = status & 0xFF;
        var kind = k is >= 1 and <= 9 ? (ErrorKind)k : ErrorKind.UnknownError;
        int position = (status >> 8) - 1;
        uint set = detail.Set;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        fixed (byte* r = detail.Reason)
        {
            field = Text(f, 32);
            reason = Text(r, 128);
        }

        throw new ChebException(
            kind,
            position >= 0 ? position : null,
            field,
            reason,
            (set & HasExpected) != 0 ? detail.Expected : null,
            (set & HasFound) != 0 ? detail.Found : null,
            (set & HasIndex) != 0 ? detail.Index : null,
            (set & HasExpectedValue) != 0 ? detail.ExpectedValue : null,
            (set & HasFoundValue) != 0 ? detail.FoundValue : null);
    }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }

    private static string Describe(ErrorKind kind, int? position, string field, string reason)
    {
        var sb = new StringBuilder(kind.ToString());
        if (position is not null)
        {
            sb.Append(", argument ").Append(position.Value);
        }

        if (field.Length > 0)
        {
            sb.Append(", field ").Append(field);
        }

        if (reason.Length > 0)
        {
            sb.Append(": ").Append(reason);
        }

        return sb.ToString();
    }
}
