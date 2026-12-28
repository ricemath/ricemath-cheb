Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Cheb

Module Program
    Const Eps64 As Double = 2.220446049250313E-16
    Const Eps32 As Double = 1.1920928955078125E-07

    Private Function Root() As String
        Dim env As String = Environment.GetEnvironmentVariable("CHEB_REPO")
        If Not String.IsNullOrEmpty(env) Then
            Return env
        End If
        Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        Do While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_cheb.h"))
            dir = dir.Parent
        Loop
        If dir Is Nothing Then
            Throw New InvalidOperationException("The repository root is not found. Set CHEB_REPO.")
        End If
        Return dir.FullName
    End Function

    Private Function ReadTable(name As String) As List(Of Dictionary(Of String, String))
        Dim rows As New List(Of Dictionary(Of String, String))()
        Dim head() As String = Nothing
        For Each line As String In File.ReadAllLines(Path.Combine(Root(), "tests", "fixtures", name & ".tsv"))
            If line.StartsWith("#"c) OrElse String.IsNullOrWhiteSpace(line) Then
                Continue For
            End If
            Dim cells() As String = line.Split(ControlChars.Tab)
            If head Is Nothing Then
                head = cells
                Continue For
            End If
            Dim row As New Dictionary(Of String, String)()
            For i As Integer = 0 To head.Length - 1
                row(head(i)) = cells(i)
            Next
            rows.Add(row)
        Next
        Return rows
    End Function

    Private Function Num(row As Dictionary(Of String, String), key As String) As Double
        Return Double.Parse(row(key), CultureInfo.InvariantCulture)
    End Function

    Private Function List64(s As String) As Double()
        Return s.Split(","c).Select(Function(p) Double.Parse(p, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function List32(s As String) As Single()
        Return List64(s).Select(Function(d) CSng(d)).ToArray()
    End Function

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Throw New InvalidOperationException(what)
        End If
    End Sub

    Private Sub Near(got As Double, want As Double, tol As Double, what As String)
        Check(Math.Abs(got - want) <= tol, what & ": got " & got.ToString(CultureInfo.InvariantCulture) & ", want " & want.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: numbers only (interval, array of numbers, one point), Double.
    Private Sub ReplayEval()
        Dim table = ReadTable("eval")
        For Each r In table
            Dim tol As Double = Num(r, "k") * Eps64 * (Num(r, "csum") + Num(r, "dterm"))
            Dim got As Double = Cheb.EvalSeriesOn(New Interval(Num(r, "a"), Num(r, "b")), List64(r("coeffs")), Num(r, "t"))
            Near(got, Num(r, "o"), tol, "eval " & r("set"))
        Next
        Check(table.Count > 10, "eval rows " & table.Count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: Single.
    Private Sub ReplayEvalSingle()
        Dim table = ReadTable("eval_f32")
        For Each r In table
            Dim tol As Double = Num(r, "k") * Eps32 * (Num(r, "csum") + Num(r, "dterm"))
            Dim got As Single = Cheb.EvalSeriesOn(New IntervalF32(CSng(Num(r, "a")), CSng(Num(r, "b"))), List32(r("coeffs")), CSng(Num(r, "t")))
            Near(got, Num(r, "o"), tol, "eval_f32 " & r("set"))
        Next
        Check(table.Count > 10, "eval_f32 rows " & table.Count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: array in, array out.
    Private Sub ReplayCoeffs()
        Dim table = ReadTable("coeffs")
        For Each r In table
            Dim want() As Double = List64(r("coeffs"))
            Dim tol As Double = Num(r, "k_vc") * Eps64 * Num(r, "vscale")
            Dim got(want.Length - 1) As Double
            If r("kind") = "first" Then
                Cheb.ValuesFirstToCoeffs(List64(r("values")), got)
            Else
                Cheb.ValuesToCoeffs(List64(r("values")), got)
            End If
            For i As Integer = 0 To got.Length - 1
                Near(got(i), want(i), tol, "coeffs " & r("function") & " i=" & i.ToString(CultureInfo.InvariantCulture))
            Next
        Next
        Check(table.Count > 10, "coeffs rows " & table.Count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: structure (Interval record in).
    Private Sub ReplayIntegral()
        Dim count As Integer = 0
        For Each r In ReadTable("calculus")
            If r("op") <> "definite_integral" Then
                Continue For
            End If
            Dim tol As Double = Num(r, "k") * Num(r, "unit")
            Dim got As Double = Cheb.DefiniteIntegral(New Interval(Num(r, "a"), Num(r, "b")), List64(r("coeffs")))
            Near(got, Num(r, "o"), tol, "definite_integral " & r("set"))
            count += 1
        Next
        Check(count > 0, "no integral rows")
    End Sub

    ' Form: measured number with a standard deviation. The value is the eval row; zero input deviation gives a finite deviation.
    Private Sub ReplayUncertain()
        For Each r In ReadTable("eval")
            If Num(r, "a") <> -1.0 OrElse Num(r, "b") <> 1.0 Then
                Continue For
            End If
            Dim c() As Double = List64(r("coeffs"))
            Dim zero(c.Length - 1) As Double
            Dim u As UncertainValue = Cheb.EvalSeriesU(c, zero, Num(r, "t"))
            Dim tol As Double = Num(r, "k") * Eps64 * (Num(r, "csum") + Num(r, "dterm"))
            Near(u.Value, Num(r, "o"), tol, "eval_series_u " & r("set"))
            Check(u.StdDev >= 0.0 AndAlso Not Double.IsNaN(u.StdDev), "deviation " & u.StdDev.ToString(CultureInfo.InvariantCulture))
        Next
        Dim one() As Double = {1.0, 2.0}
        Dim dev() As Double = {0.5, 0.25}
        Dim v As UncertainValue = Cheb.EvalSeriesU(one, dev, 0.0)
        ' 1 + 2 T1(0) = 1; the deviation is sqrt(0.5^2 + (0.25 * 0)^2) = 0.5.
        Near(v.Value, 1.0, 1.0E-15, "value")
        Near(v.StdDev, 0.5, 1.0E-15, "deviation")
    End Sub

    ' Form: a rejected input. The exception has the kind and the field.
    Private Sub Errors()
        Dim kind As ErrorKind = ErrorKind.UnknownError
        Dim caught As Boolean = False
        Try
            Cheb.EvalSeries(New Double() {}, 0.5)
        Catch e As ChebException
            caught = True
            kind = e.Kind
            Check(e.ArgumentPosition.HasValue AndAlso e.ArgumentPosition.Value = 0, "position")
        End Try
        Check(caught AndAlso kind = ErrorKind.EmptySlice, "kind " & kind.ToString())

        caught = False
        Try
            Cheb.DefiniteIntegral(New Interval(1.0, 0.0), New Double() {1.0, 2.0})
        Catch e As ChebException
            caught = True
            Check(e.Kind = ErrorKind.InvalidInput, "kind " & e.Kind.ToString())
            Check(Not String.IsNullOrEmpty(e.Field), "no field")
        End Try
        Check(caught, "no exception for a bad interval")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub Coverage()
        Dim page As String = File.ReadAllText(Path.Combine(Root(), "vb", "README.md"))
        Dim names As New HashSet(Of String)(GetType(Cheb).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        Dim missing As New List(Of String)()
        For Each m As Match In Regex.Matches(page, "^### `([A-Za-z]+)`", RegexOptions.Multiline)
            count += 1
            If Not names.Contains(m.Groups(1).Value) Then
                missing.Add(m.Groups(1).Value)
            End If
        Next
        Check(count > 40, "functions on the page: " & count.ToString(CultureInfo.InvariantCulture))
        Check(missing.Count = 0, "not in the assembly: " & String.Join(", ", missing))
    End Sub

    Function Main(args() As String) As Integer
        If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_CHEB_LIB")) Then
            Dim built As String = Path.Combine(Root(), "target", "release", "libricemath_cheb_capi.so")
            If File.Exists(built) Then
                Environment.SetEnvironmentVariable("RICEMATH_CHEB_LIB", built)
            End If
        End If
        Dim tests As New List(Of KeyValuePair(Of String, Action)) From {
            New KeyValuePair(Of String, Action)("Version", Sub() Check(Cheb.Version().Length > 0, "empty version")),
            New KeyValuePair(Of String, Action)("Eval", AddressOf ReplayEval),
            New KeyValuePair(Of String, Action)("EvalSingle", AddressOf ReplayEvalSingle),
            New KeyValuePair(Of String, Action)("Coeffs", AddressOf ReplayCoeffs),
            New KeyValuePair(Of String, Action)("Integral", AddressOf ReplayIntegral),
            New KeyValuePair(Of String, Action)("Uncertain", AddressOf ReplayUncertain),
            New KeyValuePair(Of String, Action)("Errors", AddressOf Errors),
            New KeyValuePair(Of String, Action)("Coverage", AddressOf Coverage)
        }
        Dim failed As Integer = 0
        For Each t In tests
            Try
                t.Value.Invoke()
                Console.WriteLine("PASS " & t.Key)
            Catch e As Exception
                failed += 1
                Console.Error.WriteLine("FAIL " & t.Key & ": " & e.ToString())
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function
End Module
