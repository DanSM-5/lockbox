package io.github.dansm5.lockbox

/** File-name rules for copying between Android's document pickers and app storage (no Android APIs: unit-tested on the JVM). */
object Names {
    /** [name] made safe to use as a single path component; [fallback] if nothing usable is left. */
    fun safe(name: String?, fallback: String): String {
        val cleaned = (name ?: "")
            .replace('/', '_')
            .replace('\\', '_')
            .filter { it >= ' ' }
            .trim()
        return if (cleaned.isEmpty() || cleaned == "." || cleaned == "..") fallback else cleaned
    }

    /**
     * [name], or "name (2).ext", "name (3).ext"… — the first one not in [taken], which is then added.
     * Comparison ignores case: shared storage on Android usually does.
     * The extension starts at the first dot, so "photos.tar.gz.age" becomes "photos (2).tar.gz.age".
     */
    fun unique(name: String, taken: MutableSet<String>): String {
        if (taken.add(name.lowercase())) return name
        val dot = name.indexOf('.', startIndex = 1)
        val stem = if (dot > 0) name.substring(0, dot) else name
        val ext = if (dot > 0) name.substring(dot) else ""
        var n = 2
        while (true) {
            val candidate = "$stem ($n)$ext"
            if (taken.add(candidate.lowercase())) return candidate
            n++
        }
    }

    /** True if [needed] bytes fit in [free] bytes, keeping a safety margin for the system. */
    fun fits(needed: Long, free: Long, margin: Long = 20L * 1024 * 1024): Boolean = needed <= free - margin
}
