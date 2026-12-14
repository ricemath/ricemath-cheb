--  The public constants of the crate, as in src/error.rs and src/lib.rs.
package Ricemath_Cheb
  with SPARK_Mode => On, Pure
is
   --  The version of the Rust crate (Cargo.toml).
   Version : constant String := "0.1.1";

   --  A length or an order, as the Rust usize (64 bits).
   type Size_Type is mod 2 ** 64;

   --  The largest slice length that a routine accepts (4097 = 2^12 + 1).
   Max_Len : constant Size_Type := 4097;

   --  The largest matrix order and the largest degree of roots.
   Max_Order : constant Size_Type := 256;
end Ricemath_Cheb;
