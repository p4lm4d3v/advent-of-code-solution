param (
  [Parameter(Mandatory = $true)]
  [int]$year,
  [Parameter(Mandatory = $true)]
  [int]$day
)


function Vrite {
  param (
    [string]$path,
    [string[]]$lines
  )

  foreach ($line in $lines) {
    $line | Out-File -FilePath $path -Append -Encoding utf8
  }
}

function Invoke {
  param (
    [string]$path,
    [scriptblock]$block
  )
  
  $originalDirectory = Get-Location

  try {
    Set-Location -Path $path
    & $block
  }
  finally {
    Set-Location -Path $originalDirectory
  }
}

function Create-Part {
  param (
    [int]$n
  )

  cargo new --bin part$n *>&1 | Out-Null

  Invoke -path part$n -block {
    Remove-Item Cargo.toml
    New-Item -ItemType File -Path Cargo.toml *>&1 | Out-Null
    Vrite -path Cargo.toml -lines @(
      "[package]",
      "name = `"part$n`"",
      "version = `"0.1.0`"",
      "",
      "[dependencies]",
      "d$day = { path = `"..`" }"
    )

    Invoke -path src -block {
      New-Item -ItemType File -Path input$n.txt *>&1 | Out-Null 
      Remove-Item main.rs
      New-Item -ItemType File -Path main.rs *>&1 | Out-Null
      Vrite -path main.rs -lines @(
        "extern crate d$day;",
        "",
        "fn main() {",
        "    let input = include_str!(`"./input$n.txt`");",
        "    let output = process(input);",
        "    dbg!(output);",
        "}",
        "",
        "fn process(input: &str) -> i32 {",
        "    todo!()",
        "}"
      )
    }
  }
}

if ( -Not (Test-Path -Path y$year)) {
  New-Item -ItemType Directory -Path y$year *>&1 | Out-Null
}

Invoke -path y$year {
  if ( -Not (Test-Path -Path d$day)) {
    cargo new --lib d$day *>&1 | Out-Null
    Invoke -path d$day -block {
      Create-Part -n 1
      Create-Part -n 2

      Remove-Item Cargo.toml
      New-Item -ItemType File -Path Cargo.toml *>&1 | Out-Null
      Vrite -path Cargo.toml -lines @(
        "[package]",
        "name = `"d$day`"",
        "version = `"0.1.0`"",
        "",
        "[[bin]]",
        "name = `"part1`"",
        "path = `"part1/src/main.rs`"",
        "",
        "[[bin]]",
        "name = `"part2`"",
        "path = `"part2/src/main.rs`"",
        "",
        "[dependencies]"
      )

      Invoke -path src -block {
        Remove-Item lib.rs
        New-Item -ItemType File -Path lib.rs *>&1 | Out-Null
      }

      New-Item -ItemType Directory -Path tests *>&1 | Out-Null
    }
  } 
  else {
    Write-Output "Day $day in year $year already exists!"
  }

  code d$day
}

Set-Location -Path y$year
Set-Location -Path d$day
l
