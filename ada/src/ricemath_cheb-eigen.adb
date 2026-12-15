with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Eigen
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Eps : constant Real := Real'Model_Epsilon;
   type Reflection is record
      Tau, V1, V2 : Real := 0.0;
      Len         : Positive;
   end record;

   function Reflector (X, Y, Z : Real; Len : Positive) return Reflection;
   procedure Apply
     (H                              : in out Vector;
      Base, Count, Stride, Component : Natural;
      R                              : Reflection);
   procedure Francis_Step
     (H : in out Vector; N, Low, High : Natural; Sum, Product : Real);
   procedure Quadratic (H : Vector; N, I : Natural; Re, Im : in out Vector);
   function Small
     (H : Vector; N, I, High : Natural; Norm : in out Real) return Boolean;
   procedure Shift_Pair
     (H : Vector; N, High, Since : Natural; Sum, Product : out Real);
   procedure Drive_QR
     (H      : in out Vector;
      N      : Positive;
      Re, Im : in out Vector;
      Result : out Error);
   function Validate (H : Vector; N : Size_Type; Re, Im : Vector) return Error;
   function Scale_To_Unit (H : in out Vector; N : Positive) return Real;
   procedure Sort_Pairs (Re, Im : in out Vector);

   function Reflector (X, Y, Z : Real; Len : Positive) return Reflection is
      Sigma             : Real := Y * Y;
      Norm, Beta, Denom : Real;
   begin
      if Len = 3 then
         Sigma := Sigma + Z * Z;
      end if;
      if Sigma = 0.0 then
         return (0.0, 0.0, 0.0, Len);
      end if;
      Norm := Fn.Sqrt (X * X + Sigma);
      Beta := (if X >= 0.0 then -Norm else Norm);
      Denom := X - Beta;
      if Denom = 0.0 or else Beta = 0.0 then
         return (0.0, 0.0, 0.0, Len);
      end if;
      return
        ((Beta - X) / Beta,
         Y / Denom,
         (if Len = 3 then Z / Denom else 0.0),
         Len);
   end Reflector;

   --  Apply I - tau*v*v^T to rows or columns selected by the strides.
   procedure Apply
     (H                              : in out Vector;
      Base, Count, Stride, Component : Natural;
      R                              : Reflection)
   is
      P         : Natural := Base;
      Dot, Step : Real;
   begin
      if R.Tau = 0.0 then
         return;
      end if;
      for I in 1 .. Count loop
         Dot := H (H'First + P);
         Dot := Dot + R.V1 * H (H'First + P + Component);
         if R.Len = 3 then
            Dot := Dot + R.V2 * H (H'First + P + 2 * Component);
         end if;
         Step := R.Tau * Dot;
         H (H'First + P) := H (H'First + P) - Step;
         H (H'First + P + Component) :=
           H (H'First + P + Component) - R.V1 * Step;
         if R.Len = 3 then
            H (H'First + P + 2 * Component) :=
              H (H'First + P + 2 * Component) - R.V2 * Step;
         end if;
         P := P + Stride;
      end loop;
   end Apply;

   procedure Francis_Step
     (H : in out Vector; N, Low, High : Natural; Sum, Product : Real)
   is
      H00 : constant Real := H (H'First + Low * N + Low);
      H10 : constant Real := H (H'First + (Low + 1) * N + Low);
      H01 : constant Real := H (H'First + Low * N + Low + 1);
      H11 : constant Real := H (H'First + (Low + 1) * N + Low + 1);
      X   : Real := H00 * H00 + H01 * H10 - Sum * H00 + Product;
      Y   : Real := H10 * (H00 + H11 - Sum);
      Z   : Real := H10 * H (H'First + (Low + 2) * N + Low + 1);
      R   : Reflection;
      C0  : Natural;
   begin
      for K in Low .. High - 2 loop
         if K > Low then
            X := H (H'First + K * N + K - 1);
            Y := H (H'First + (K + 1) * N + K - 1);
            Z := H (H'First + (K + 2) * N + K - 1);
         end if;
         R := Reflector (X, Y, Z, 3);
         C0 := (if K = Low then K else K - 1);
         Apply (H, K * N + C0, High - C0 + 1, 1, N, R);
         Apply (H, Low * N + K, Natural'Min (K + 3, High) - Low + 1, N, 1, R);
         if K > Low then
            H (H'First + (K + 1) * N + K - 1) := 0.0;
            H (H'First + (K + 2) * N + K - 1) := 0.0;
         end if;
      end loop;
      X := H (H'First + (High - 1) * N + High - 2);
      Y := H (H'First + High * N + High - 2);
      R := Reflector (X, Y, 0.0, 2);
      Apply (H, (High - 1) * N + High - 2, 2 + 1, 1, N, R);
      Apply (H, Low * N + High - 1, High - Low + 1, N, 1, R);
      H (H'First + High * N + High - 2) := 0.0;
   end Francis_Step;

   procedure Quadratic (H : Vector; N, I : Natural; Re, Im : in out Vector) is
      A                              : Real := H (H'First + I * N + I);
      B                              : Real := H (H'First + I * N + I + 1);
      C                              : Real := H (H'First + (I + 1) * N + I);
      D                              : Real :=
        H (H'First + (I + 1) * N + I + 1);
      Scale                          : constant Real :=
        Real'Max
          (Real'Max (Real'Max (Real'Max (abs A, abs B), abs C), abs D), 1.0);
      Trace, Det, Disc, Root, R1, R2 : Real;
   begin
      A := A / Scale;
      B := B / Scale;
      C := C / Scale;
      D := D / Scale;
      Trace := A + D;
      Det := A * D - B * C;
      Disc := Trace * Trace - 2.0 * 2.0 * Det;
      if Disc >= 0.0 then
         Root := Fn.Sqrt (Disc);
         R1 :=
           (if Trace >= 0.0
            then (Trace + Root) * 0.5
            else (Trace - Root) * 0.5);
         R2 := (if R1 = 0.0 then 0.0 else Det / R1);
         Re (Re'First + I) := R1 * Scale;
         Re (Re'First + I + 1) := R2 * Scale;
         Im (Im'First + I) := 0.0;
         Im (Im'First + I + 1) := 0.0;
      else
         R1 := Trace * 0.5 * Scale;
         R2 := Fn.Sqrt (-Disc) * 0.5 * Scale;
         Re (Re'First + I) := R1;
         Re (Re'First + I + 1) := R1;
         Im (Im'First + I) := -R2;
         Im (Im'First + I + 1) := R2;
      end if;
   end Quadratic;

   function Small
     (H : Vector; N, I, High : Natural; Norm : in out Real) return Boolean
   is
      Diag   : constant Real :=
        abs H (H'First + (I - 1) * N + I - 1) + abs H (H'First + I * N + I);
      Scale  : Real := Diag;
      Sum, V : Real;
   begin
      if Diag = 0.0 then
         if Norm < 0.0 then
            Sum := 0.0;
            for Row in 0 .. High loop
               for Col in Integer'Max (Row - 1, 0) .. High loop
                  V := H (H'First + Row * N + Col);
                  Sum := Sum + V * V;
               end loop;
            end loop;
            Norm := Fn.Sqrt (Sum);
         end if;
         Scale := Norm;
      end if;
      return abs H (H'First + I * N + I - 1) <= Eps * Scale;
   end Small;

   procedure Shift_Pair
     (H : Vector; N, High, Since : Natural; Sum, Product : out Real)
   is
      A         : constant Real := H (H'First + (High - 1) * N + High - 1);
      B         : constant Real := H (H'First + (High - 1) * N + High);
      C         : constant Real := H (H'First + High * N + High - 1);
      D         : constant Real := H (H'First + High * N + High);
      Ex, Shift : Real;
   begin
      if Since = 10 or else Since = 20 then
         Ex := abs C + abs H (H'First + (High - 1) * N + High - 2);
         Shift := D + Ex;
         Sum := Shift + Shift;
         Product := Shift * Shift;
      else
         Sum := A + D;
         Product := A * D - B * C;
      end if;
   end Shift_Pair;

   procedure Drive_QR
     (H      : in out Vector;
      N      : Positive;
      Re, Im : in out Vector;
      Result : out Error)
   is
      High               : Natural := N - 1;
      Low, Since, Steps  : Natural := 0;
      Norm, Sum, Product : Real;
   begin
      Result := (Kind => Ok);
      loop
         Norm := -1.0;
         while High > 0 and then Small (H, N, High, High, Norm) loop
            Re (Re'First + High) := H (H'First + High * N + High);
            Im (Im'First + High) := 0.0;
            H (H'First + High * N + High - 1) := 0.0;
            High := High - 1;
            Since := 0;
            Norm := -1.0;
         end loop;
         if High = 0 then
            Re (Re'First + 0) := H (H'First + 0);
            Im (Im'First + 0) := 0.0;
            return;
         end if;
         Norm := -1.0;
         if High = 1 or else Small (H, N, High - 1, High, Norm) then
            Quadratic (H, N, High - 1, Re, Im);
            if High >= 2 then
               H (H'First + (High - 1) * N + High - 2) := 0.0;
            end if;
            if High = 1 then
               return;
            end if;
            High := High - 2;
            Since := 0;
         else
            Low := High;
            Norm := -1.0;
            while Low > 0 and then not Small (H, N, Low, High, Norm) loop
               Low := Low - 1;
            end loop;
            if Low > 0 then
               H (H'First + Low * N + Low - 1) := 0.0;
            end if;
            if Steps = 30 * N then
               Result := (No_Convergence, Name ("Francis QR"));
               return;
            end if;
            Steps := Steps + 1;
            Since := Since + 1;
            Shift_Pair (H, N, High, Since, Sum, Product);
            Francis_Step (H, N, Low, High, Sum, Product);
         end if;
      end loop;
   end Drive_QR;

   function Validate (H : Vector; N : Size_Type; Re, Im : Vector) return Error
   is
      E : Error;
   begin
      if N = 0 then
         return (Empty_Slice, Name ("h"));
      elsif N > Max_Order then
         return (Too_Large, Name ("n"), N, Max_Order);
      end if;
      E := Check_Len ("h", Size_Type (H'Length), N * N);
      if E.Kind = Ok then
         E := Check_Len ("re", Size_Type (Re'Length), N);
      end if;
      if E.Kind = Ok then
         E := Check_Len ("im", Size_Type (Im'Length), N);
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      for I in 0 .. Natural (N) - 1 loop
         for J in Integer'Max (I - 1, 0) .. Natural (N) - 1 loop
            if not H (H'First + I * Natural (N) + J)'Valid then
               return (Invalid_Input, Name ("h"), Name ("must be finite"));
            end if;
         end loop;
      end loop;
      return (Kind => Ok);
   end Validate;

   function Scale_To_Unit (H : in out Vector; N : Positive) return Real is
      Largest    : Real := 0.0;
      Factor     : Real := 1.0;
      Guard      : Natural := 0;
      Multiplier : Real;
   begin
      for V of H loop
         Largest := Real'Max (Largest, abs V);
      end loop;
      while Largest > 0.0
        and then (Largest < 1.0 or else Largest >= 2.0)
        and then Guard < 8192
      loop
         Multiplier := (if Largest >= 2.0 then 0.5 else 2.0);
         exit when Largest >= 2.0 and then Guard >= 4096;
         for I in 0 .. N - 1 loop
            for J in Integer'Max (I - 1, 0) .. N - 1 loop
               H (H'First + I * N + J) := H (H'First + I * N + J) * Multiplier;
            end loop;
         end loop;
         Largest := Largest * Multiplier;
         Factor := Factor * (if Multiplier = 0.5 then 2.0 else 0.5);
         Guard := Guard + 1;
      end loop;
      return Factor;
   end Scale_To_Unit;

   procedure Sort_Pairs (Re, Im : in out Vector) is
      R, V : Real;
      J    : Natural;
   begin
      for I in 1 .. Re'Length - 1 loop
         R := Re (Re'First + I);
         V := Im (Im'First + I);
         J := I;
         while J > 0
           and then (Re (Re'First + J - 1) > R
                     or else (Re (Re'First + J - 1) = R
                              and then Im (Im'First + J - 1) > V))
         loop
            Re (Re'First + J) := Re (Re'First + J - 1);
            Im (Im'First + J) := Im (Im'First + J - 1);
            J := J - 1;
         end loop;
         Re (Re'First + J) := R;
         Im (Im'First + J) := V;
      end loop;
   end Sort_Pairs;

   procedure Hessenberg_Eigenvalues
     (H      : in out Vector;
      N      : Size_Type;
      Re, Im : in out Vector;
      Result : out Error)
   is
      Factor : Real;
      Order  : Natural;
   begin
      Result := Validate (H, N, Re, Im);
      if Result.Kind /= Ok then
         return;
      end if;
      Order := Natural (N);
      for I in 2 .. Order - 1 loop
         for J in 0 .. I - 2 loop
            H (H'First + I * Order + J) := 0.0;
         end loop;
      end loop;
      Factor := Scale_To_Unit (H, Order);
      Drive_QR (H, Order, Re, Im, Result);
      if Result.Kind /= Ok then
         return;
      end if;
      if Factor /= 1.0 then
         for K in 0 .. Order - 1 loop
            Re (Re'First + K) := Re (Re'First + K) * Factor;
            Im (Im'First + K) := Im (Im'First + K) * Factor;
         end loop;
      end if;
      Sort_Pairs (Re, Im);
   end Hessenberg_Eigenvalues;
end Ricemath_Cheb.Eigen;
