with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Barycentric;

package body Test_Points is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   type Fields is array (Positive range <>) of Unbounded_String;

   function Split (S : String) return Fields;
   procedure Test_F64 (T : in out Fixture);
   procedure Test_F32 (T : in out Fixture);

   function Split (S : String) return Fields is
      F     : Fields (1 .. 6);
      Start : Positive := S'First;
      K     : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ASCII.HT then
            F (K) := To_Unbounded_String (S (Start .. I - 1));
            Start := I + 1;
            K := K + 1;
         end if;
      end loop;
      F (K) := To_Unbounded_String (S (Start .. S'Last));
      return F;
   end Split;

   generic
      type Real is digits <>;
      Suffix : String;
   package Replay is
      procedure Run;
   end Replay;

   package body Replay is
      package B is new Ricemath_Cheb.Barycentric (Real);
      package P renames B.P;
      use type P.Vector;
      X, W        : B.Vector (7 .. 4104) := [others => 9.0];
      E           : Error;
      File        : Ada.Text_IO.File_Type;
      Count, Sets : Natural := 0;
      Eps         : constant Long_Float := Long_Float (Real'Model_Epsilon);
      procedure Generate (First, Weights : Boolean; V : in out B.Vector);
      procedure Errors;
      procedure Nested;
      procedure Fixtures;

      procedure Generate (First, Weights : Boolean; V : in out B.Vector) is
      begin
         if Weights then
            if First then
               B.Barycentric_Weights_First (V, E);
            else
               B.Barycentric_Weights_Second (V, E);
            end if;
         elsif First then
            P.Chebyshev_Points_First (V, E);
         else
            P.Chebyshev_Points_Second (V, E);
         end if;
      end Generate;

      --  Given empty or excessive storage, when called, then all four routines
      --  return the Rust error kind, name and details without a write.
      procedure Errors is
      begin
         for First in Boolean loop
            for Weights in Boolean loop
               X := [others => 9.0];
               Generate (First, Weights, X (7 .. 6));
               Assert (E = (Empty_Slice, Name ("out")), "empty output");
               Generate (First, Weights, X);
               Assert
                 (E = (Too_Large, Name ("out"), 4098, 4097), "large output");
               Assert (X = [X'Range => 9.0], "output changed on error");
            end loop;
         end loop;
      end Errors;

      --  Given second-kind sets, when the size doubles, then even nodes agree.
      procedure Nested is
         Sizes : constant array (Positive range <>) of Positive :=
           [1, 2, 8, 64, 2048];
      begin
         for M of Sizes loop
            P.Chebyshev_Points_Second (X (7 .. 7 + M), E);
            Assert (E.Kind = Ok, "small nested set");
            P.Chebyshev_Points_Second (W (7 .. 7 + 2 * M), E);
            Assert (E.Kind = Ok, "large nested set");
            for J in 0 .. M loop
               Assert
                 (abs (X (7 + J) - W (7 + 2 * J)) <= Real'Model_Epsilon,
                  "nested node");
            end loop;
         end loop;
      end Nested;
      procedure Fixtures is
      begin
         --  Given every points fixture row, when replayed in its type, then points
         --  and weights meet k*eps and the Rust symmetry, order and sign properties.
         Ada.Text_IO.Open
           (File,
            Ada.Text_IO.In_File,
            "tests/fixtures/points" & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Line (Line'First .. Line'First + 3) /= "kind"
               then
                  declare
                     F     : constant Fields := Split (Line);
                     N     : constant Positive :=
                       Positive'Value (To_String (F (2)));
                     J     : constant Natural :=
                       Natural'Value (To_String (F (3)));
                     First : constant Boolean := To_String (F (1)) = "first";
                     Bound : constant Long_Float :=
                       Long_Float'Value (To_String (F (6))) * Eps;
                  begin
                     if J = 0 then
                        Generate (First, False, X (7 .. 6 + N));
                        Assert (E.Kind = Ok, "points: " & Display (E));
                        Generate (First, True, W (7 .. 6 + N));
                        Assert (E.Kind = Ok, "weights: " & Display (E));
                        Sets := Sets + 1;
                     end if;
                     Assert
                       (abs (Long_Float (X (7 + J))
                             - Long_Float'Value (To_String (F (4))))
                        <= Bound,
                        "point: " & Line);
                     Assert
                       (abs (Long_Float (W (7 + J))
                             - Long_Float'Value (To_String (F (5))))
                        <= Bound,
                        "weight: " & Line);
                     Assert (X (7 + J) = -X (6 + N - J), "symmetry: " & Line);
                     Assert
                       (J = 0 or else X (7 + J) > X (6 + J), "order: " & Line);
                     Assert
                       ((W (7 + J) < 0.0) = (J mod 2 = 1),
                        "weight sign: " & Line);
                     if N mod 2 = 1 then
                        Assert (X (7 + N / 2) = 0.0, "middle node");
                     end if;
                     if not First and then N > 1 then
                        Assert (X (7) = -1.0 and then X (6 + N) = 1.0, "ends");
                        Assert
                          (abs W (7) = 0.5 and then abs W (6 + N) = 0.5,
                           "end weights");
                     end if;
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert
           (Count = 13004 and then Sets = 32,
            "all point and weight rows replayed");
      end Fixtures;

      procedure Run is
      begin
         Fixtures;
         Errors;
         Nested;
      end Run;
   end Replay;

   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
      package R is new Replay (Long_Float, "");
   begin
      R.Run;
   end Test_F64;

   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
      package R is new Replay (Float, "_f32");
   begin
      R.Run;
   end Test_F32;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Points and weights f64", Test_F64'Access));
      Result.Add_Test
        (Caller.Create ("Points and weights f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Points;
