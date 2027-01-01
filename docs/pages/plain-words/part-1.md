# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### series_multiply_x

**In plain words:** Gives a new curve by multiplying a stored curve by position in the library's scaled range. Use it when a load curve needs a factor that changes with scaled position.

### series_from_monomial

**In plain words:** Gives the library's short list for a curve described by powers of position. Use it when a formula from your work must become a curve that this library can read.

### series_to_monomial

**In plain words:** Gives a description in powers of position from the library's stored curve. Use it when another calculation at work needs that form of the curve.

### barycentric_derivative

**In plain words:** Finds the slope at a chosen place from readings at the library's prescribed places, including the ends when there are several readings. Use it to study how a measured load changes between readings without first storing a curve.

### barycentric_derivative_first

**In plain words:** Finds the slope from readings at the library's prescribed places strictly inside the range. Use it when measurements of a load omit the ends and you need its change at a chosen place.

### derivative_at

**In plain words:** Tells you the slope of a stored curve at a chosen place. Use it when a load calculation needs the local change rather than a new curve of slopes.

### derivative_n

**In plain words:** Gives a stored curve for a chosen number of repeated slope calculations. Use it when you need to examine how the slope of a load curve itself changes across a range.

### integral_between

**In plain words:** Gives the signed area under a stored curve between chosen places. Use it to total a load over part of a beam; reversing the places reverses the sign.

### clenshaw_curtis_weights

**In plain words:** Gives factors for adding readings to find the area under their fitted curve. Use it to total a sampled load when readings follow the library's prescribed spacing and include both ends of the range.

### fejer_weights

**In plain words:** Gives factors for finding the area under a curve fitted to readings strictly inside the range. Use it to total a sampled load when measurements follow the library's prescribed spacing but exclude the ends.

### series_quotient

**In plain words:** Gives a stored curve that approximates the result of dividing one curve by another. Use it when a calculation needs a ratio across a range where the dividing curve never reaches zero.

### series_compose

**In plain words:** Gives a stored curve that approximates applying one curve to the results of another. Use it to combine stages of a calculation when the first stage stays within the next curve's range.

### series_extrema

**In plain words:** Finds the smallest and largest values of a stored curve and where they occur. Use it to locate the lightest and heaviest loads over a chosen range, including its ends.

### fast_work_len

**In plain words:** Tells you how much temporary storage to reserve for a fast conversion between readings and a stored curve. Use it before preparing memory for a large set of measurements.

### values_to_coeffs_fast

**In plain words:** Gives a stored curve from readings at the library's prescribed places, including the ends when there are several readings. Use this fast conversion when a large set of measurements must become a curve for later calculations.

### values_first_to_coeffs_fast

**In plain words:** Gives a stored curve from readings at the library's prescribed places strictly inside the range. Use this fast conversion for large sets of measurements that omit the ends.

### coeffs_to_values_fast

**In plain words:** Gives readings of a stored curve at the library's prescribed places, including the ends when there are several readings. Use this fast conversion when a calculation needs many load values across the range.

### coeffs_to_values_first_fast

**In plain words:** Gives readings of a stored curve at the library's prescribed places strictly inside the range. Use this fast conversion when a calculation needs many load values without readings at the ends.

### amplitude_phase

**In plain words:** Gives the size and angle of a result with real and imaginary parts, together with their uncertainties. Use it when a measurement calculation has independent errors in those parts; it rejects results too small to give a meaningful angle.
