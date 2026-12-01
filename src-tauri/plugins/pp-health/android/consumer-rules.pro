# The plugin classes are created by name from the Rust side (register_android_plugin).
-keep class com.barracudapps.pocketpharma.health.** { *; }
# Health Connect client library: reflection-free, but its transitive protobuf-lite classes warn under R8.
-dontwarn androidx.health.**
-dontwarn com.google.protobuf.**
