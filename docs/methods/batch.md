# Methods: batch

## eval_series_batch

Call `eval_series` once for each point, in input order. Copy each successful scalar
result without arithmetic. Write NaN for an invalid point and keep the first error
and its index. Continue through the remaining points. A shared coefficient error
has no index. A length error writes nothing. This wrapper adds no formula.
The scalar method is in [clenshaw.md](clenshaw.md#eval_series).

## eval_series_on_batch

Apply the same steps with `eval_series_on` and one shared interval. The interval
map and the recurrence are those of the scalar call. The wrapper changes no sum
order and uses no fused multiply-add.
