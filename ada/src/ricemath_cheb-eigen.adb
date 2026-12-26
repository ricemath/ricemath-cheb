with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Eigen
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Mirror is record
      Tau : Real := 0.0;
      V   : Vector (0 .. 2) := [1.0, 0.0, 0.0];
      Len : Positive;
   end record;
   procedure Hessenberg_Eigenvalues
     (H      : in out Vector;
      N      : Size_Type;
      Re, Im : in out Vector;
      Result : out Error)
   is
      Factor    : Real := 1.0;
      R, V, Mul : Real;
      Largest   : Real := 0.0;
      Guard     : Natural := 0;
      J         : Natural;
      Order     : constant Natural := Natural (Size_Type'Min (N, Max_Order));
      function Ix (I, J : Natural) return Natural
      is (H'First + I * Order + J);
      function Reflect (X, Y, Z : Real; Len : Positive) return Mirror;
      procedure Apply (Base, Count, Stride, Axis : Natural; R : Mirror);
      procedure QR_Step (Low, High : Natural; Sum, Prod : Real);
      procedure Quadratic (I : Natural);
      function Small (I, High : Natural; Norm : in out Real) return Boolean;
      procedure Drive_QR;
      procedure Prepare;
      procedure Finish;
      function Reflect (X, Y, Z : Real; Len : Positive) return Mirror is
         Sigma             : Real := Y * Y;
         Norm, Beta, Denom : Real;
      begin
         if Len = 3 then
            Sigma := Sigma + Z * Z;
         end if;
         if Sigma = 0.0 then
            return (0.0, [1.0, 0.0, 0.0], Len);
         end if;
         Norm := Fn.Sqrt (X * X + Sigma);
         Beta := (if X >= 0.0 then -Norm else Norm);
         Denom := X - Beta;
         if Denom = 0.0 or else Beta = 0.0 then
            return (0.0, [1.0, 0.0, 0.0], Len);
         end if;
         return
           ((Beta - X) / Beta,
            [1.0, Y / Denom, (if Len = 3 then Z / Denom else 0.0)],
            Len);
      end Reflect;
      procedure Apply (Base, Count, Stride, Axis : Natural; R : Mirror) is
         P         : Natural := Base;
         Dot, Step : Real;
      begin
         if R.Tau = 0.0 then
            return;
         end if;
         for I in 1 .. Count loop
            Dot := H (H'First + P);
            for J in 1 .. R.Len - 1 loop
               Dot := Dot + R.V (J) * H (H'First + P + J * Axis);
            end loop;
            Step := R.Tau * Dot;
            for J in 0 .. R.Len - 1 loop
               H (H'First + P + J * Axis) :=
                 H (H'First + P + J * Axis) - R.V (J) * Step;
            end loop;
            P := P + Stride;
         end loop;
      end Apply;
      procedure QR_Step (Low, High : Natural; Sum, Prod : Real) is
         H00            : constant Real := H (Ix (Low, Low));
         H10            : constant Real := H (Ix (Low + 1, Low));
         X              : Real :=
           H00 * H00 + H (Ix (Low, Low + 1)) * H10 - Sum * H00 + Prod;
         Y              : Real :=
           H10 * (H00 + H (Ix (Low + 1, Low + 1)) - Sum);
         Z              : Real := H10 * H (Ix (Low + 2, Low + 1));
         R              : Mirror;
         C0, Len, Count : Natural;
      begin
         for K in Low .. High - 1 loop
            Len := Natural'Min (3, High - K + 1);
            if K > Low then
               X := H (Ix (K, K - 1));
               Y := H (Ix (K + 1, K - 1));
               Z := (if Len = 3 then H (Ix (K + 2, K - 1)) else 0.0);
            end if;
            R := Reflect (X, Y, Z, Len);
            C0 := (if K = Low then K else K - 1);
            Apply (K * Order + C0, High - C0 + 1, 1, Order, R);
            Count := Natural'Min (K + 3, High) - Low + 1;
            Apply (Low * Order + K, Count, Order, 1, R);
            if K > Low then
               for J in 1 .. Len - 1 loop
                  H (Ix (K + J, K - 1)) := 0.0;
               end loop;
            end if;
         end loop;
      end QR_Step;
      procedure Quadratic (I : Natural) is
         A                           : constant Real := H (Ix (I, I));
         B                           : constant Real := H (Ix (I, I + 1));
         C                           : constant Real := H (Ix (I + 1, I));
         D                           : constant Real := H (Ix (I + 1, I + 1));
         S                           : constant Real :=
           Real'Max
             (Real'Max (Real'Max (Real'Max (abs A, abs B), abs C), abs D),
              1.0);
         Tr, Det, Disc, Root, R1, R2 : Real;
      begin
         Tr := A / S + D / S;
         Det := (A / S) * (D / S) - (B / S) * (C / S);
         Disc := Tr * Tr - 2.0 * 2.0 * Det;
         if Disc >= 0.0 then
            Root := Fn.Sqrt (Disc);
            R1 := (Tr + (if Tr >= 0.0 then Root else -Root)) * 0.5;
            R2 := (if R1 = 0.0 then 0.0 else Det / R1);
            Re (Re'First + I .. Re'First + I + 1) := [R1 * S, R2 * S];
            Im (Im'First + I .. Im'First + I + 1) := [0.0, 0.0];
         else
            R1 := Tr * 0.5 * S;
            R2 := Fn.Sqrt (-Disc) * 0.5 * S;
            Re (Re'First + I .. Re'First + I + 1) := [R1, R1];
            Im (Im'First + I .. Im'First + I + 1) := [-R2, R2];
         end if;
      end Quadratic;
      function Small (I, High : Natural; Norm : in out Real) return Boolean is
         S : constant Real := abs H (Ix (I - 1, I - 1)) + abs H (Ix (I, I));
      begin
         if S = 0.0 and then Norm < 0.0 then
            Norm := 0.0;
            for Row in 0 .. High loop
               for Col in Integer'Max (Row - 1, 0) .. High loop
                  Norm := Norm + H (Ix (Row, Col)) * H (Ix (Row, Col));
               end loop;
            end loop;
            Norm := Fn.Sqrt (Norm);
         end if;
         return
           abs H (Ix (I, I - 1))
           <= Real'Model_Epsilon * (if S = 0.0 then Norm else S);
      end Small;
      procedure Drive_QR is
         High              : Natural := Order - 1;
         Low, Since, Steps : Natural := 0;
         Norm, Sum, Prod   : Real;
      begin
         loop
            Norm := -1.0;
            while High > 0 and then Small (High, High, Norm) loop
               Re (Re'First + High) := H (Ix (High, High));
               Im (Im'First + High) := 0.0;
               H (Ix (High, High - 1)) := 0.0;
               High := High - 1;
               Since := 0;
               Norm := -1.0;
            end loop;
            if High = 0 then
               Re (Re'First) := H (Ix (0, 0));
               Im (Im'First) := 0.0;
               return;
            end if;
            Norm := -1.0;
            if High = 1 or else Small (High - 1, High, Norm) then
               Quadratic (High - 1);
               if High >= 2 then
                  H (Ix (High - 1, High - 2)) := 0.0;
               end if;
               if High = 1 then
                  return;
               end if;
               High := High - 2;
               Since := 0;
            else
               Low := High;
               Norm := -1.0;
               while Low > 0 and then not Small (Low, High, Norm) loop
                  Low := Low - 1;
               end loop;
               if Low > 0 then
                  H (Ix (Low, Low - 1)) := 0.0;
               end if;
               if Steps = 30 * Order then
                  Result := (No_Convergence, Name ("Francis QR"));
                  return;
               end if;
               Steps := Steps + 1;
               Since := Since + 1;
               if Since = 10 or else Since = 20 then
                  Sum :=
                    H (Ix (High, High))
                    + (abs H (Ix (High, High - 1))
                       + abs H (Ix (High - 1, High - 2)));
                  Prod := Sum * Sum;
                  Sum := Sum + Sum;
               else
                  Sum := H (Ix (High - 1, High - 1)) + H (Ix (High, High));
                  Prod :=
                    H (Ix (High - 1, High - 1))
                    * H (Ix (High, High))
                    - H (Ix (High - 1, High)) * H (Ix (High, High - 1));
               end if;
               QR_Step (Low, High, Sum, Prod);
            end if;
         end loop;
      end Drive_QR;
      procedure Scale;

      procedure Scale is
      begin
         for V of H loop
            Largest := Real'Max (Largest, abs V);
         end loop;
         while Largest > 0.0
           and then (Largest < 1.0 or else Largest >= 2.0)
           and then Guard < 8192
         loop
            Mul := (if Largest >= 2.0 then 0.5 else 2.0);
            exit when Largest >= 2.0 and then Guard >= 4096;
            for V of H loop
               V := V * Mul;
            end loop;
            Largest := Largest * Mul;
            Factor := Factor * (if Mul = 0.5 then 2.0 else 0.5);
            Guard := Guard + 1;
         end loop;
      end Scale;
      procedure Prepare is
      begin
         if N = 0 then
            Result := (Empty_Slice, Name ("h"));
            return;
         elsif N > Max_Order then
            Result := (Too_Large, Name ("n"), N, Max_Order);
            return;
         end if;
         Result := Check_Len ("h", Size_Type (H'Length), N * N);
         if Result.Kind = Ok then
            Result := Check_Len ("re", Size_Type (Re'Length), N);
         end if;
         if Result.Kind = Ok then
            Result := Check_Len ("im", Size_Type (Im'Length), N);
         end if;
         if Result.Kind /= Ok then
            return;
         end if;
         for I in 0 .. Order - 1 loop
            for J in Integer'Max (I - 1, 0) .. Order - 1 loop
               if not H (Ix (I, J))'Valid then
                  Result :=
                    (Invalid_Input, Name ("h"), Name ("must be finite"));
                  return;
               end if;
            end loop;
         end loop;
         for I in 2 .. Order - 1 loop
            for J in 0 .. I - 2 loop
               H (Ix (I, J)) := 0.0;
            end loop;
         end loop;
         Scale;
      end Prepare;
      procedure Finish is
      begin
         for K in 0 .. Order - 1 loop
            Re (Re'First + K) := Re (Re'First + K) * Factor;
            Im (Im'First + K) := Im (Im'First + K) * Factor;
         end loop;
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
      end Finish;
   begin
      Prepare;
      if Result.Kind /= Ok then
         return;
      end if;
      Drive_QR;
      if Result.Kind = Ok then
         Finish;
      end if;
   end Hessenberg_Eigenvalues;
end Ricemath_Cheb.Eigen;
