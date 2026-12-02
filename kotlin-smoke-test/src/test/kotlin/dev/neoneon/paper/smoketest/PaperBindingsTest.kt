package dev.neoneon.paper.smoketest

import dev.neoneon.paper.Api
import dev.neoneon.paper.LibraryList
import dev.neoneon.paper.librarySearchApi
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

class PaperBindingsTest {
    @Test
    fun loadsTheLibrariesThroughJna() {
        val libraries = LibraryList().use { it.libraries() }

        assertTrue(libraries.isNotEmpty())
        assertTrue(libraries.any { it.identifier == "BERLIN" })
    }

    @Test
    fun librarySearchApiIsTheSearchApiIfSet() {
        val berlin = assertNotNull(LibraryList().use { it.libraryForIdentifier("BERLIN") })

        val searchApi = assertIs<Api.K10plusSru>(librarySearchApi(berlin))

        assertEquals("opac-de-1", searchApi.database)
    }

    @Test
    fun librarySearchApiIsTheApiWithoutASearchApi() {
        val haw = assertNotNull(LibraryList().use { it.libraryForIdentifier("HAW") })

        assertEquals(haw.api, librarySearchApi(haw))
    }
}
