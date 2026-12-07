#!/usr/bin/env bash

set -euo pipefail

report_dir=$1
acceptance=$2

mkdir -p "$report_dir"
report_dir=$(realpath "$report_dir")

surefire=org.apache.maven.plugins:maven-surefire-plugin:3.5.2
maven=(mvn --batch-mode --no-transfer-progress)

if [[ $acceptance == true ]]; then
    script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
    patch_file="$script_dir/vehicle-compatibility.patch"
    git apply --check --ignore-space-change "$patch_file"
    git apply --ignore-space-change "$patch_file"
fi

"${maven[@]}" clean

unit_exit=0
acceptance_exit=0
report_exit=0

"${maven[@]}" test-compile "${surefire}:test" \
    '-Dtest=*Test' || unit_exit=$?

printf '%s\n' "$unit_exit" >"$report_dir/unit.exit"

if [[ -d target/surefire-reports ]]; then
    mkdir -p "$report_dir/unit"
    find target/surefire-reports -maxdepth 1 -type f -name 'TEST-*.xml' \
        -exec cp {} "$report_dir/unit/" \;
fi

if [[ $acceptance == true ]]; then
    rm -rf target/surefire-reports target/cucumber.json target/site/cucumber-pretty

    cucumber_args=(
        -classpath %classpath
        io.cucumber.core.cli.Main
        --plugin pretty
        --plugin json:target/cucumber.json
        --plugin html:target/site/cucumber-pretty/index.html
        --glue steps
        --snippets camelcase
        features
    )

    "${maven[@]}" org.codehaus.mojo:exec-maven-plugin:3.5.0:exec \
        -Dexec.executable=java \
        -Dexec.classpathScope=test \
        "-Dexec.args=${cucumber_args[*]}" || acceptance_exit=$?

    if [[ -s target/cucumber.json ]]; then
        cp target/cucumber.json "$report_dir/"

        pretty_output="$PWD/target/site/pretty-reports"
        pretty="$pretty_output/cucumber-html-reports"

        rm -rf "$pretty_output" "$report_dir/pretty"

        pretty_java_home=${PRETTY_JAVA_HOME:-${JAVA_HOME:-}}

        if [[ -z $pretty_java_home || ! -x $pretty_java_home/bin/java ]]; then
            echo '::error::Java 17 or newer is required for Cucumber PrettyReports.'
            report_exit=1
        elif JAVA_HOME="$pretty_java_home" PATH="$pretty_java_home/bin:$PATH" \
            "${maven[@]}" -f "$script_dir/pretty-reports.xml" \
                -Dreport.input="$report_dir" \
                -Dreport.output="$pretty_output" \
                net.masterthought:maven-cucumber-reporting:5.11.0:generate &&
            [[ -s $pretty/overview-features.html ]]; then
            cp -R "$pretty" "$report_dir/pretty"
        else
            echo '::error::Cucumber PrettyReports generation failed or report missing.'
            report_exit=1
        fi
    else
        echo '::error::Cucumber JSON report missing or empty: target/cucumber.json'
        acceptance_exit=1
    fi

    native=target/site/cucumber-pretty

    if [[ -f $native && -s $native ]]; then
        mkdir -p "$report_dir/cucumber"
        cp "$native" "$report_dir/cucumber/index.html"
    elif [[ -s $native/index.html ]]; then
        cp -R "$native" "$report_dir/cucumber"
    else
        echo '::error::Cucumber HTML report missing or empty.'
        report_exit=1
    fi

    printf '%s\n' "$acceptance_exit" >"$report_dir/acceptance.exit"
fi

if ((unit_exit != 0 || acceptance_exit != 0 || report_exit != 0)); then
    exit 1
fi
