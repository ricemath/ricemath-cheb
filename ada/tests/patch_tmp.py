p = 'ada/tests/test_algebra.adb'
s = open(p).read()
s = s.replace("""         NaN   : constant Vector := [0.0 / (if Real'Last > 0.0 then 0.0 else 1.0)];
         pragma Unreferenced (NaN);
""", """         NaN   : constant Vector := [Real'Invalid_Value];
""")
s = s.replace("""            Series_Add ([1.0, 1.0], One, Z, E);""", """            Series_Add (NaN, One, Z, E);
            Expect (E, "InvalidInput", "a", "add NaN a");
            Series_Multiply (One, [1.0, Real'Invalid_Value], Z2, E);
            Expect (E, "InvalidInput", "b", "multiply NaN b");
            Series_Add ([1.0, 1.0], One, Z, E);""")
a = s.index('               if To_String (F (2)) = "error" then')
b = s.index('               else\n                  declare\n                     Av : constant Vector := List')
new = """               if To_String (F (2)) = "error" then
                  declare
                     Bad : constant Vector :=
                       (if To_String (F (3)) = "empty" then Vector'(1 .. 0 => 0.0)
                        else [Real'Invalid_Value]);
                     Y   : Vector (0 .. 1) := [others => 1.0];
                     W   : Vector (0 .. 1) := [others => 1.0];
                  begin
                     if Op = "series_multiply_x" then
                        Series_Multiply_X (Bad, Y, E);
                     elsif Op = "series_from_monomial" then
                        Series_From_Monomial (Bad, Y, E);
                     else
                        Series_To_Monomial (Bad, Y, W, E);
                     end if;
                     Expect (E, To_String (F (4)), To_String (F (5)), Tag);
                     Check (Y = [1.0, 1.0] and then W = [1.0, 1.0], Tag & ": changed");
                  end;
"""
s = s[:a] + new + s[b:]
s = s.replace('Check (Count = 27, Tag_Count (Label, Count));', 'Check (Count = 27, Label & ": monomial rows" & Count\'Image);')
s = s[:s.index('   function Tag_Count')]
s += open('ada/tests/tail_tmp.txt').read()
s = s.replace('with Ada.Characters.Handling;\n', '')
open(p, 'w').write(s)
m = open('ada/tests/test_main.adb').read()
m = m.replace('with Ricemath_Cheb; use Ricemath_Cheb;', 'with Ricemath_Cheb; use Ricemath_Cheb;\nwith Test_Algebra;', 1)
m = m.replace('      return Result;\n   end Suite;', '      Result.Add_Test (Test_Algebra.Suite);\n      return Result;\n   end Suite;', 1)
open('ada/tests/test_main.adb', 'w').write(m)
