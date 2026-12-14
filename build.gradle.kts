import java.util.Locale

plugins {
    alias(libs.plugins.detekt)
    alias(libs.plugins.kotlinter) apply false
    alias(libs.plugins.gradle.versions)
    alias(kotlinx.plugins.serialization) apply false
    alias(libs.plugins.aboutlibraries) apply false
    alias(libs.plugins.aboutlibraries.android) apply false
    alias(libs.plugins.firebase.crashlytics) apply false
    alias(libs.plugins.google.services) apply false
    alias(libs.plugins.moko) apply false
    alias(libs.plugins.sqldelight) apply false
}

// ktlint (lintKotlin / formatKotlin) in every module. Rules are set in .editorconfig.
subprojects {
    apply(plugin = "org.jmailen.kotlinter")
}

// One detekt run over the whole repo, no compilation needed. Existing findings are in the baseline.
// Run: ./gradlew detekt. After fixing baseline entries or adding rules: ./gradlew detektBaseline.
detekt {
    source.setFrom(rootDir)
    config.setFrom("config/detekt/detekt.yml")
    baseline = file("config/detekt/baseline.xml")
    buildUponDefaultConfig = true
    parallel = true
}

tasks.withType<dev.detekt.gradle.Detekt>().configureEach {
    include("**/*.kt", "**/*.kts")
    exclude("**/build/**", "**/resources/**", "rust/**", ".git/**", "presentation/widget/**")
}

tasks.withType<dev.detekt.gradle.DetektCreateBaselineTask>().configureEach {
    include("**/*.kt", "**/*.kts")
    exclude("**/build/**", "**/resources/**", "rust/**", ".git/**", "presentation/widget/**")
}

tasks.named("dependencyUpdates", com.github.benmanes.gradle.versions.updates.DependencyUpdatesTask::class.java).configure {
    rejectVersionIf {
        val stableKeyword = listOf("RELEASE", "FINAL", "GA").any { candidate.version.uppercase(Locale.ROOT).contains(it) }
        val regex = "^[0-9,.v-]+(-r)?$".toRegex()
        val isStable = stableKeyword || regex.matches(candidate.version)
        isStable.not()
    }
    // optional parameters
    checkForGradleUpdate = true
    outputFormatter = "json"
    outputDir = "build/dependencyUpdates"
    reportfileName = "report"
}

tasks.register("clean", Delete::class) {
    delete(rootProject.layout.buildDirectory)
}
