with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Construct;
with Ricemath_Cheb.Uncertainty;

package body Test_Construct is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

   type Fields is array (Positive range <>) of Unbounded_String;

   function Split (S : String; Sep : Character) return Fields;
   function Num (S : String) return Long_Float;
   procedure Check (Ok : Boolean; Text : String);
   function Rows (Path : String) return Fields;
   function Kind_Name (E : Error) return String;
   function Label_Of (E : Error) return String;

   function Split (S : String; Sep : Character) return Fields is
      Result : Fields (1 .. 1 + Ada.Strings.Fixed.Count (S, "" & Sep));
      First  : Positive := S'First;
      Index  : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = Sep then
            Result (Index) := To_Unbounded_String (S (First .. I - 1));
            Index := Index + 1;
            First := I + 1;
         end if;
      end loop;
      Result (Index) := To_Unbounded_String (S (First .. S'Last));
      return Result;
   end Split;

   --  Python float text to Long_Float (Ada needs a dot before an exponent).
   function Num (S : String) return Long_Float is
      E : constant Natural := Ada.Strings.Fixed.Index (S, "e");
   begin
      if E > 0 and then Ada.Strings.Fixed.Index (S, ".") = 0 then
         return
           Long_Float'Value (S (S'First .. E - 1) & ".0" & S (E .. S'Last));
      end if;
      return Long_Float'Value (S);
   end Num;

   procedure Check (Ok : Boolean; Text : String) is
   begin
      AUnit.Assertions.Assert (Ok, Text);
   end Check;

   function Kind_Name (E : Error) return String
   is (case E.Kind is
         when Ok              => "Ok",
         when Invalid_Input   => "InvalidInput",
         when Too_Large       => "TooLarge",
         when Length_Mismatch => "LengthMismatch",
         when Slice_Too_Short => "SliceTooShort",
         when Empty_Slice     => "EmptySlice",
         when No_Convergence  => "NoConvergence");

   function Label_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input   => Names.To_String (E.Input_Name),
         when Too_Large       => Names.To_String (E.Large_Name),
         when Length_Mismatch => Names.To_String (E.Mismatch_Name),
         when Slice_Too_Short => Names.To_String (E.Short_Name),
         when Empty_Slice     => Names.To_String (E.Empty_Name),
         when others          => "");

   --  The data lines of a reference file (no comments).
   function Rows (Path : String) return Fields is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Append (Result, Line & ASCII.LF);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Split (Slice (Result, 1, Length (Result) - 1), ASCII.LF);
   end Rows;

   generic
      type Real is digits <>;
      Label : String;
      Suffix : String;
   procedure Replay;

   procedure Replay is
      package K is new Ricemath_Cheb.Construct (Real);
      use K;
      use type K.Vector;
      package U is new Ricemath_Cheb.Uncertainty (Real);

      function List (S : String) return Vector;
      procedure Replay_Rows;
      procedure Replay_Amplitude_Phase;
      procedure Fixed_Errors;

      --  nan and inf in a reference file both give a value that is not finite.
      function List (S : String) return Vector is
         Parts  : constant Fields := Split (S, ',');
         Result : Vector (0 .. Parts'Length - 1);
      begin
         for I in Parts'Range loop
            declare
               Text : constant String := To_String (Parts (I));
            begin
               Result (I - 1) :=
                 (if Text = "nan" or else Text = "inf"
                  then Real'Invalid_Value
                  else Real (Num (Text)));
            end;
         end loop;
         return Result;
      end List;

      procedure Replay_Rows is
         Count : Natural := 0;
         Fails : Natural := 0;
      begin
         for Row of Rows ("tests/data/quotient_compose" & Suffix & ".tsv") loop
            declare
               F    : constant Fields := Split (To_String (Row), ASCII.HT);
               Op   : constant String := To_String (F (1));
               N    : constant Natural := Natural'Value (To_String (F (4)));
               Bad  : constant Boolean := To_String (F (5)) = "error";
               WLen : constant Natural :=
                 (if Bad then Natural'Value (To_String (F (8))) else 2 * N);
               Y    : Vector (0 .. N - 1) := [others => 7.0];
               W    : Vector (0 .. WLen - 1) := [others => 7.0];
               E    : Error;
               Tag  : constant String :=
                 Label & " " & Op & " " & To_String (F (4));
            begin
               if Op = "series_quotient" then
                  Series_Quotient
                    (List (To_String (F (2))),
                     List (To_String (F (3))),
                     Y,
                     W,
                     E);
               else
                  Series_Compose
                    (List (To_String (F (2))),
                     List (To_String (F (3))),
                     Y,
                     W,
                     E);
               end if;
               if not Bad and then Op = "series_quotient" then
                  declare
                     A     : constant Vector := List (To_String (F (2)));
                     B     : constant Vector := List (To_String (F (3)));
                     Calls : Natural := 0;
                     function Sample (X : Real) return Real;
                     function Sample (X : Real) return Real is
                     begin
                        Calls := Calls + 1;
                        return K.T.C.Sum (A, X) / K.T.C.Sum (B, X);
                     end Sample;
                     procedure Build is new K.From_Fn (Sample);
                  begin
                     Y := [others => 7.0];
                     Build (-1.0, 1.0, Y, W, E);
                     Check (Calls = N, Label & ": From_Fn sample count");
                  end;
               end if;
               if Bad then
                  Check
                    (Kind_Name (E) = To_String (F (6))
                     and then Label_Of (E) = To_String (F (7)),
                     Tag & ": got " & Kind_Name (E) & " " & Label_Of (E));
                  for V of Y loop
                     Check (V = 7.0, Tag & ": coeffs changed");
                  end loop;
                  Fails := Fails + 1;
               else
                  Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
                  declare
                     Want : constant Fields := Split (To_String (F (5)), ',');
                     Unit : constant Long_Float := Num (To_String (F (7)));
                     Tol  : constant Long_Float := Num (To_String (F (8)));
                  begin
                     Check (Want'Length = N, Tag & ": length");
                     for I in Y'Range loop
                        Check
                          (abs (Long_Float (Y (I))
                                - Num (To_String (Want (I + 1))))
                           <= Tol * Unit,
                           Tag & ": value" & I'Image);
                     end loop;
                  end;
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Check (Count = 40 and then Fails = 7, Label & ": row counts");
      end Replay_Rows;

      --  Given fixed-length sampling, then lengths are checked before F, samples
      --  use the mapped endpoints, and a bad sample leaves Coeffs unchanged.
      procedure Fixed_Errors is
         Calls : Natural := 0;
         Fail  : Boolean := False;
         function Sample (X : Real) return Real;
         function Sample (X : Real) return Real is
         begin
            Calls := Calls + 1;
            return (if Fail then Real'Invalid_Value else X);
         end Sample;
         procedure Build is new K.From_Fn (Sample);
         Y     : Vector (3 .. 4) := [others => 7.0];
         W     : Vector (5 .. 7) := [others => 9.0];
         E     : Error;
      begin
         Build (0.0, 2.0, Y, W, E);
         Check (E.Kind = Ok and then Calls = 2, Label & ": mapped samples");
         Check (Y = [1.0, 1.0], Label & ": endpoint coefficients");
         Check (W = [0.0, 2.0, 9.0], Label & ": work tail unchanged");
         Calls := 0;
         Build (0.0, 2.0, Y (3 .. 3), W, E);
         Check
           (E.Kind = Ok and then Calls = 1 and then Y (3) = 1.0,
            Label & ": midpoint sample");
         Calls := 0;
         Build (0.0, 2.0, Y, W (5 .. 5), E);
         Check
           (E.Kind = Slice_Too_Short and then Calls = 0,
            Label & ": short work");
         Build (0.0, 2.0, Y (4 .. 3), W, E);
         Check
           (E.Kind = Empty_Slice and then Calls = 0, Label & ": empty coeffs");
         Build (2.0, 0.0, Y, W, E);
         Check
           (E.Kind = Invalid_Input and then Calls = 0,
            Label & ": bad interval");
         Build (Real'Invalid_Value, 2.0, Y, W, E);
         Check
           (E.Kind = Invalid_Input and then Calls = 0,
            Label & ": nonfinite a");
         Y := [others => 7.0];
         Fail := True;
         Build (0.0, 2.0, Y, W, E);
         Check
           (E.Kind = Invalid_Input and then Calls = 1 and then Y = [7.0, 7.0],
            Label & ": bad sample stops before transform");
      end Fixed_Errors;

      --  Port of the Rust test, and one invalid input for each name.
      procedure Replay_Amplitude_Phase is
         Pi           : constant Long_Float := 3.14159265358979323846;
         A, As, P, Ps : Real := 0.0;
         E            : Error;
      begin
         U.Amplitude_Phase (0.0, 0.1, 2.0, 0.1, A, As, P, Ps, E);
         Check (E.Kind = Ok and then A = 2.0, Label & ": amp");
         Check
           (abs (Long_Float (P) - Pi / 2.0) < 1.0e-6
            and then As > 0.0
            and then Ps > 0.0,
            Label & ": phase");
         U.Amplitude_Phase (3.0, 0.0, 4.0, 0.0, A, As, P, Ps, E);
         Check (E.Kind = Ok and then A = 5.0, Label & ": 3-4-5");
         U.Amplitude_Phase (-1.0, 0.0, -0.0, 0.0, A, As, P, Ps, E);
         Check
           (E.Kind = Ok and then abs (abs (Long_Float (P)) - Pi) < 1.0e-6,
            Label & ": negative zero gives -pi");
         for Case_No in 1 .. 3 loop
            U.Amplitude_Phase
              ((if Case_No = 3 then 0.5 else Real (Case_No - 1) / 10.0),
               0.5,
               (if Case_No = 2 then 0.1 else 0.0),
               0.5,
               A,
               As,
               P,
               Ps,
               E);
            Check
              (Kind_Name (E) = "InvalidInput"
               and then Label_Of (E) = "amplitude",
               Label & ": zero within uncertainty");
         end loop;
         U.Amplitude_Phase (1.0, -1.0, 1.0, 0.0, A, As, P, Ps, E);
         Check (Label_Of (E) = "std_dev", Label & ": negative std_dev");
         U.Amplitude_Phase
           (Real'Invalid_Value, 0.0, 1.0, 0.0, A, As, P, Ps, E);
         Check (Label_Of (E) = "re", Label & ": NaN re");
         A := 9.0;
         U.Amplitude_Phase (0.0, 0.0, 0.0, 0.0, A, As, P, Ps, E);
         Check
           (E.Kind = Invalid_Input and then A = 9.0,
            Label & ": unchanged on error");
      end Replay_Amplitude_Phase;
   begin
      Replay_Rows;
      Fixed_Errors;
      Replay_Amplitude_Phase;
   end Replay;

   procedure Replay_F64 is new Replay (Long_Float, "f64", "");
   procedure Replay_F32 is new Replay (Float, "f32", "_f32");

   procedure Test_F64 (T : in out Fixture);
   procedure Test_F32 (T : in out Fixture);

   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_F64;
   end Test_F64;

   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_F32;
   end Test_F32;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Construct replay, f64", Test_F64'Access));
      Result.Add_Test
        (Caller.Create ("Construct replay, f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Construct;
