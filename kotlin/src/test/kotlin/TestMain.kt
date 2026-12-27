import com.ricemath.cheb.kotlin.ChebException
import com.ricemath.cheb.kotlin.ErrorKind
import com.ricemath.cheb.kotlin.Interval
import com.ricemath.cheb.kotlin.IntervalF32
import com.ricemath.cheb.kotlin.UncertainValue
import com.ricemath.cheb.kotlin.UncertainValueF32
import com.ricemath.cheb.kotlin.barycentricEval
import com.ricemath.cheb.kotlin.barycentricEvalFirst
import com.ricemath.cheb.kotlin.barycentricWeightsFirst
import com.ricemath.cheb.kotlin.barycentricWeightsSecond
import com.ricemath.cheb.kotlin.chebyshevPointsFirst
import com.ricemath.cheb.kotlin.chebyshevPointsSecond
import com.ricemath.cheb.kotlin.coeffsToValuesU
import com.ricemath.cheb.kotlin.definiteIntegral
import com.ricemath.cheb.kotlin.evalSeries
import com.ricemath.cheb.kotlin.evalSeriesOn
import com.ricemath.cheb.kotlin.evalSeriesU
import com.ricemath.cheb.kotlin.valuesFirstToCoeffs
import com.ricemath.cheb.kotlin.valuesToCoeffs
import com.ricemath.cheb.kotlin.valuesToCoeffsU
import java.io.File
import kotlin.math.abs

private val root = File(System.getProperty("cheb.repo", "."))
private const val EPS64 = 2.220446049250313E-16
private const val EPS32 = 1.1920928955078125E-7
private val wrapperFile =
    File(root, "kotlin/src/main/kotlin/com/ricemath/cheb/kotlin/Cheb.kt")

private fun check(ok: Boolean, what: String) {
    if (!ok) throw AssertionError(what)
}

private fun near(got: Double, want: Double, tol: Double, what: String) =
    check(abs(got - want) <= tol, "$what: got $got, want $want, tolerance $tol")

private fun read(name: String): List<Map<String, String>> {
    val lines = File(root, "tests/fixtures/$name.tsv").readLines()
        .filter { !it.startsWith("#") && it.isNotBlank() }
    val head = lines.first().split("\t")
    return lines.drop(1).map { line -> head.zip(line.split("\t")).toMap() }
}

private fun list64(s: String) = s.split(",").map { it.toDouble() }.toDoubleArray()
private fun list32(s: String) = s.split(",").map { it.toDouble().toFloat() }.toFloatArray()
private fun Map<String, String>.num(k: String) = getValue(k).toDouble()

private fun camel(s: String) = s.split("_").mapIndexed { i, p ->
    if (i == 0) p else p.replaceFirstChar { it.uppercase() }
}.joinToString("")

private fun coverage() {
    val header = File(root, "capi/include/ricemath_cheb.h").readText()
    val names = Regex("^(?:int32_t|const char \\*) (rm_cheb_\\w+)\\(", RegexOption.MULTILINE)
        .findAll(header).map { it.groupValues[1] }.toList()
    check(names.isNotEmpty(), "the header scan found no function")
    val source = wrapperFile.readText()
    val signatures = Regex("^fun (\\w+)\\(([^\\n]*)$", RegexOption.MULTILINE)
        .findAll(source).map { it.groupValues[1] to it.groupValues[2] }.toList()
    val listed = File(root, "kotlin/not-in-this-package.tsv").readLines()
        .filter { it.isNotBlank() }.map { it.split("\t")[0] }.toSet()
    val missing = names.filter { c ->
        var base = c.removePrefix("rm_cheb_")
        val f32 = base.endsWith("_f32")
        if (f32) base = base.removeSuffix("_f32")
        val name = camel(base)
        val has = signatures.any { (n, sig) ->
            n == name && (!f32 || Regex("Float|IntervalF32").containsMatchIn(sig))
        }
        !has && c !in listed
    }
    check(missing.isEmpty(), "no Kotlin function and no line in not-in-this-package.tsv for $missing")
    println("PASS coverage functions=${names.size}")
}

private fun errors() {
    try {
        chebyshevPointsFirst(DoubleArray(0))
        throw AssertionError("an empty array was accepted")
    } catch (e: ChebException) {
        check(e.kind() == ErrorKind.EMPTY_SLICE, "kind ${e.kind()}")
        check(e.field() == "out", "field ${e.field()}")
    }
    try {
        evalSeries(DoubleArray(0), 0.0)
        throw AssertionError("an empty series was accepted")
    } catch (e: ChebException) {
        check(e.kind() == ErrorKind.EMPTY_SLICE, "kind ${e.kind()}")
    }
    try {
        valuesToCoeffs(DoubleArray(3), DoubleArray(2))
        throw AssertionError("a length mismatch was accepted")
    } catch (e: ChebException) {
        check(e.kind() == ErrorKind.LENGTH_MISMATCH, "kind ${e.kind()}")
    }
    println("PASS errors")
}

private fun points(table: List<Map<String, String>>, f32: Boolean, eps: Double) {
    for (r in table) {
        val n = r.getValue("n").toInt()
        val j = r.getValue("j").toInt()
        val first = r["kind"] == "first"
        val tol = r.num("k") * eps
        val x: Double
        val w: Double
        if (f32) {
            val p = FloatArray(n)
            val q = FloatArray(n)
            if (first) { chebyshevPointsFirst(p); barycentricWeightsFirst(q) }
            else { chebyshevPointsSecond(p); barycentricWeightsSecond(q) }
            x = p[j].toDouble(); w = q[j].toDouble()
        } else {
            val p = DoubleArray(n)
            val q = DoubleArray(n)
            if (first) { chebyshevPointsFirst(p); barycentricWeightsFirst(q) }
            else { chebyshevPointsSecond(p); barycentricWeightsSecond(q) }
            x = p[j]; w = q[j]
        }
        near(x, r.num("x"), tol, "points ${r["kind"]} n=$n j=$j")
        near(w, r.num("w"), tol, "weights ${r["kind"]} n=$n j=$j")
    }
}

private fun eval(table: List<Map<String, String>>, f32: Boolean, eps: Double) {
    for (r in table) {
        val tol = r.num("k") * eps * (r.num("csum") + r.num("dterm"))
        val got = if (f32) {
            evalSeriesOn(IntervalF32(r.num("a").toFloat(), r.num("b").toFloat()),
                list32(r.getValue("coeffs")), r.num("t").toFloat()).toDouble()
        } else {
            evalSeriesOn(Interval(r.num("a"), r.num("b")), list64(r.getValue("coeffs")), r.num("t"))
        }
        near(got, r.num("o"), tol, "eval ${r["set"]} t=${r["t"]}")
    }
}

private fun interp(table: List<Map<String, String>>, f32: Boolean, eps: Double) {
    for (r in table) {
        val tol = r.num("k") * eps * r.num("lam")
        val first = r["kind"] == "first"
        val got = if (f32) {
            val v = list32(r.getValue("values")); val x = r.num("x").toFloat()
            (if (first) barycentricEvalFirst(v, x) else barycentricEval(v, x)).toDouble()
        } else {
            val v = list64(r.getValue("values")); val x = r.num("x")
            if (first) barycentricEvalFirst(v, x) else barycentricEval(v, x)
        }
        near(got, r.num("o"), tol, "interp ${r["kind"]} ${r["function"]} x=${r["x"]}")
    }
}

private fun coeffs(table: List<Map<String, String>>, f32: Boolean, eps: Double) {
    for (r in table) {
        val first = r["kind"] == "first"
        val want = list64(r.getValue("coeffs"))
        val tol = r.num("k_vc") * eps * r.num("vscale")
        val got = DoubleArray(want.size)
        if (f32) {
            val g = FloatArray(want.size)
            val v = list32(r.getValue("values"))
            if (first) valuesFirstToCoeffs(v, g) else valuesToCoeffs(v, g)
            for (i in g.indices) got[i] = g[i].toDouble()
        } else {
            val v = list64(r.getValue("values"))
            if (first) valuesFirstToCoeffs(v, got) else valuesToCoeffs(v, got)
        }
        for (i in got.indices) near(got[i], want[i], tol, "coeffs ${r["function"]} ${r["kind"]} i=$i")
    }
}

private fun integrals(table: List<Map<String, String>>, f32: Boolean): Int {
    var count = 0
    for (r in table.filter { it["op"] == "definite_integral" }) {
        val tol = r.num("k") * r.num("unit")
        val got = if (f32) {
            definiteIntegral(IntervalF32(r.num("a").toFloat(), r.num("b").toFloat()),
                list32(r.getValue("coeffs"))).toDouble()
        } else {
            definiteIntegral(Interval(r.num("a"), r.num("b")), list64(r.getValue("coeffs")))
        }
        near(got, r.num("o"), tol, "definite_integral ${r["set"]}")
        count++
    }
    return count
}

private fun uncertain(table: List<Map<String, String>>, f32: Boolean, eps: Double) {
    for (r in table.filter { it["kind"] == "second" }) {
        val want = list64(r.getValue("coeffs"))
        val n = want.size
        val values = list64(r.getValue("values"))
        val tol = r.num("k_vc") * eps * r.num("vscale")
        val got = DoubleArray(n)
        val gotStd = DoubleArray(n)
        val back = DoubleArray(n)
        val backStd = DoubleArray(n)
        if (f32) {
            val g = FloatArray(n); val gs = FloatArray(n)
            valuesToCoeffsU(list32(r.getValue("values")), FloatArray(n), g, gs)
            for (i in 0 until n) { got[i] = g[i].toDouble(); gotStd[i] = gs[i].toDouble() }
            val b = FloatArray(n); val bs = FloatArray(n)
            coeffsToValuesU(list32(r.getValue("coeffs")), FloatArray(n), b, bs)
            for (i in 0 until n) { back[i] = b[i].toDouble(); backStd[i] = bs[i].toDouble() }
        } else {
            valuesToCoeffsU(values, DoubleArray(n), got, gotStd)
            coeffsToValuesU(want, DoubleArray(n), back, backStd)
        }
        val vmax = values.maxOf { abs(it) }
        for (i in 0 until n) {
            near(got[i], want[i], tol, "values_to_coeffs_u ${r["function"]} i=$i")
            near(gotStd[i], 0.0, 0.0, "values_to_coeffs_u std ${r["function"]} i=$i")
            near(back[i], values[i], tol * n + eps * 8 * vmax, "coeffs_to_values_u ${r["function"]} i=$i")
            near(backStd[i], 0.0, 0.0, "coeffs_to_values_u std ${r["function"]} i=$i")
        }
        val x = 0.25
        val value: Double
        val std: Double
        val plain: Double
        if (f32) {
            val u: UncertainValueF32 = evalSeriesU(list32(r.getValue("coeffs")), FloatArray(n), x.toFloat())
            value = u.value().toDouble(); std = u.stdDev().toDouble()
            plain = evalSeries(list32(r.getValue("coeffs")), x.toFloat()).toDouble()
        } else {
            val u: UncertainValue = evalSeriesU(want, DoubleArray(n), x)
            value = u.value(); std = u.stdDev()
            plain = evalSeries(want, x)
        }
        near(value, plain, 0.0, "eval_series_u ${r["function"]}")
        near(std, 0.0, 0.0, "eval_series_u std ${r["function"]}")
    }
}

private fun replay() {
    var rows = 0
    for (f32 in listOf(false, true)) {
        val sfx = if (f32) "_f32" else ""
        val eps = if (f32) EPS32 else EPS64
        val pts = read("points$sfx"); points(pts, f32, eps); rows += pts.size
        val ev = read("eval$sfx"); eval(ev, f32, eps); rows += ev.size
        val ip = read("interp$sfx"); interp(ip, f32, eps); rows += ip.size
        val cf = read("coeffs$sfx"); coeffs(cf, f32, eps); rows += cf.size
        rows += integrals(read("calculus$sfx"), f32)
        uncertain(cf, f32, eps)
    }
    check(rows > 1000, "replayed rows: $rows")
    // A function with no replay data is named here with the reason. It is not a failure.
    println("NO REPLAY DATA: derivative, integral, roots, series algebra, fromFn, minimax, " +
        "fast transforms, amplitudePhase: no data file covers them; the Java tests do not replay them")
    println("PASS replay rows=$rows")
}

private fun page() {
    val text = File(root, "kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page still says in preparation")
    check(text.contains("<!-- functions:begin -->") && text.contains("<!-- functions:end -->"),
        "the function table markers are missing")
    val names = Regex("^fun (\\w+)\\(", RegexOption.MULTILINE).findAll(wrapperFile.readText())
        .map { it.groupValues[1] }.toSet()
    val missing = names.filter { !text.contains("| `$it` |") }
    check(missing.isEmpty(), "no table line on the page for $missing")
    println("PASS page functions=${names.size}")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test: $name")
    }
}
