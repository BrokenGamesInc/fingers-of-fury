import unittest

from ps_header import parameters, problems

GOOD_LINES = (
    "#Requires -Version 7.4",
    "# usage: tool.ps1 -Path <file> [-Force]",
    "[CmdletBinding()]",
    "param(",
    "    [Parameter(Mandatory)]",
    "    [ValidateNotNullOrEmpty()]",
    "    [string]$Path,",
    "    [switch]$Force",
    ")",
    "Set-StrictMode -Version Latest",
    "$ErrorActionPreference = 'Stop'",
    "$PSNativeCommandUseErrorActionPreference = $true",
    "Write-Output $Path",
)

EMPTY_LINES = (
    "#Requires -Version 7.4",
    "# usage: tool.ps1",
    "[CmdletBinding()]",
    "param()",
    "Set-StrictMode -Version Latest",
    "$ErrorActionPreference = 'Stop'",
    "$PSNativeCommandUseErrorActionPreference = $true",
)
GOOD = "\n".join(GOOD_LINES) + "\n"
EMPTY = "\n".join(EMPTY_LINES) + "\n"


class Header(unittest.TestCase):
    def test_a_script_with_the_whole_header_passes(self) -> None:
        self.assertEqual(problems("tool.ps1", GOOD), [])

    def test_a_script_without_parameters_passes(self) -> None:
        self.assertEqual(problems("tool.ps1", EMPTY), [])

    def test_the_first_line_requires_powershell_7_4(self) -> None:
        self.assertEqual(
            problems("tool.ps1", GOOD.replace("#Requires -Version 7.4", "#Requires -Version 5.1")),
            ["line 1 must be #Requires -Version 7.4"],
        )

    def test_the_second_line_is_the_usage(self) -> None:
        self.assertEqual(
            problems("tool.ps1", GOOD.replace("# usage: tool.ps1 -Path <file> [-Force]\n", "")),
            ["line 2 must be # usage: ..."],
        )

    def test_param_needs_cmdletbinding(self) -> None:
        self.assertEqual(
            problems("tool.ps1", GOOD.replace("[CmdletBinding()]\n", "")),
            ["[CmdletBinding()] and param(...) must follow the usage line"],
        )

    def test_a_script_without_param_fails(self) -> None:
        text = GOOD.replace("[CmdletBinding()]\nparam(\n", "").replace("    [switch]$Force\n)\n", "")
        self.assertIn("[CmdletBinding()] and param(...) must follow the usage line", problems("tool.ps1", text))

    def test_the_three_settings_follow_param(self) -> None:
        text = GOOD.replace("$PSNativeCommandUseErrorActionPreference = $true\n", "")
        self.assertEqual(
            problems("tool.ps1", text),
            ["after param(...): $PSNativeCommandUseErrorActionPreference = $true"],
        )

    def test_a_setting_later_in_the_script_does_not_count(self) -> None:
        text = GOOD.replace("$ErrorActionPreference = 'Stop'\n", "") + "$ErrorActionPreference = 'Stop'\n"
        self.assertEqual(problems("tool.ps1", text), ["after param(...): $ErrorActionPreference = 'Stop'"])

    def test_an_untyped_parameter_fails(self) -> None:
        text = GOOD.replace("[switch]$Force", "$Force")
        self.assertEqual(problems("tool.ps1", text), ["parameter $Force has no type"])

    def test_a_parameter_without_validation_fails(self) -> None:
        text = GOOD.replace("    [ValidateNotNullOrEmpty()]\n", "")
        self.assertEqual(problems("tool.ps1", text), ["parameter $Path has no [Validate...] attribute"])

    def test_a_module_needs_no_param_or_usage(self) -> None:
        text = "#Requires -Version 7.4\nSet-StrictMode -Version Latest\n$ErrorActionPreference = 'Stop'\n"
        text += "$PSNativeCommandUseErrorActionPreference = $true\nfunction Get-One { 1 }\n"
        self.assertEqual(problems("tool.psm1", text), [])

    def test_a_module_still_needs_the_settings_first(self) -> None:
        text = "#Requires -Version 7.4\nfunction Get-One { 1 }\n"
        self.assertEqual(len(problems("tool.psm1", text)), 3)


class Parameters(unittest.TestCase):
    def test_attributes_types_and_names_are_split_per_parameter(self) -> None:
        body = "[Parameter(Mandatory, Position = 0)] [ValidateSet('a', 'b')] [string[]]$Name, [int]$Count = 3"
        self.assertEqual(
            parameters(body),
            [
                ("Name", ["Parameter(Mandatory, Position = 0)", "ValidateSet('a', 'b')", "string[]"]),
                ("Count", ["int"]),
            ],
        )

    def test_a_comma_inside_a_default_or_attribute_does_not_split(self) -> None:
        body = "[ValidateRange(1, 9)] [int[]]$Values = @(1, 2)"
        self.assertEqual(parameters(body), [("Values", ["ValidateRange(1, 9)", "int[]"])])


if __name__ == "__main__":
    unittest.main()
