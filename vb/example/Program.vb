Imports RiceMath.Cheb

Module Program
    Sub Main()
        ' The series 1 + 2 T1(x) + 3 T2(x), read at x = 0.5.
        Dim coeffs() As Double = {1.0, 2.0, 3.0}
        Dim value As Double = Cheb.EvalSeries(coeffs, 0.5)
        Console.WriteLine(value)

        ' A rejected input: an empty series.
        Try
            Cheb.EvalSeries(New Double() {}, 0.5)
        Catch e As ChebException
            Console.WriteLine(e.Kind.ToString())
        End Try
    End Sub
End Module
