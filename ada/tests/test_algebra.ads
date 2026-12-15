with AUnit.Test_Suites;
with Ada.Strings.Unbounded;
with Ricemath_Cheb;

--  Replay of tests/fixtures/algebra*.tsv and tests/data/monomial*.tsv, and ports of the
--  Rust tests of src/algebra.rs, for Float and Long_Float.

package Test_Algebra is
   type Fields is
     array (Positive range <>) of Ada.Strings.Unbounded.Unbounded_String;
   function Split (S : String; Sep : Character) return Fields;
   function Num (S : String) return Long_Float;
   procedure Check (Ok : Boolean; Text : String);
   function Rows (Path, Header : String) return Fields;
   function Rows (Path : String; Header : Boolean) return Fields;
   function Kind_Name (E : Ricemath_Cheb.Error) return String;
   function Label_Of (E : Ricemath_Cheb.Error) return String;
   procedure Expect (E : Ricemath_Cheb.Error; Kind, Name, At_Row : String);
   generic
      type Real is digits <>;
      type Vector is array (Natural range <>) of Real;
   package Values is
      function List (S : String) return Vector;
      procedure Close
        (At_Row : String; Y : Vector; O, Unit : String; K : Long_Float);
   end Values;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Algebra;
