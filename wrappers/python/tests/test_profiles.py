import unittest

from support import StoreTestCase, kpm


class ProfilesTest(StoreTestCase):
    def test_create_then_get_by_name(self):
        self.add_profile("releases")

        profile = kpm.get_google_profile("releases", store=self.store)

        self.assertEqual(
            profile,
            kpm.GoogleProfile(
                project="something-123456", location="europe-west2", repository="test"
            ),
        )

    def test_get_without_a_name_gives_the_selected_profile(self):
        self.add_profile("releases", selected=True)

        self.assertEqual(kpm.get_google_profile(store=self.store).repository, "test")

    def test_get_with_nothing_selected_is_not_found(self):
        self.add_profile("releases")

        with self.assertRaises(kpm.NotFoundError) as raised:
            kpm.get_google_profile(store=self.store)

        self.assertEqual(raised.exception.status, 2)
        self.assertEqual(str(raised.exception), "no google profile is selected")

    def test_list_gives_the_names_in_order(self):
        self.assertEqual(kpm.list_profiles(store=self.store), [])
        self.add_profile("test")
        self.add_profile("releases")

        self.assertEqual(kpm.list_profiles(store=self.store), ["releases", "test"])

    def test_select_is_read_back_by_read_meta(self):
        self.add_profile("releases")
        self.assertEqual(kpm.read_meta(store=self.store), kpm.ProfileMeta(selected=None))

        kpm.select_profile("releases", store=self.store)

        self.assertEqual(kpm.read_meta(store=self.store).selected, "releases")

    def test_select_of_a_profile_that_is_not_there_is_not_found(self):
        with self.assertRaises(kpm.NotFoundError):
            kpm.select_profile("releases", store=self.store)

    def test_edit_replaces_what_the_profile_points_at(self):
        self.add_profile("releases")

        kpm.edit_google_profile(
            "releases", project="p", location="l", repository="other", store=self.store
        )

        self.assertEqual(
            kpm.get_google_profile("releases", store=self.store),
            kpm.GoogleProfile(project="p", location="l", repository="other"),
        )

    def test_edit_of_a_profile_that_is_not_there_is_not_found(self):
        with self.assertRaises(kpm.NotFoundError):
            kpm.edit_google_profile(
                "releases", project="p", location="l", repository="r", store=self.store
            )

    def test_delete_removes_the_profile_and_its_selection(self):
        self.add_profile("releases", selected=True)

        kpm.delete_profile("releases", store=self.store)

        self.assertEqual(kpm.list_profiles(store=self.store), [])
        self.assertIsNone(kpm.read_meta(store=self.store).selected)

    def test_a_name_that_is_a_path_is_an_invalid_argument(self):
        with self.assertRaises(kpm.InvalidArgumentError):
            kpm.create_google_profile(
                "../escape", project="p", location="l", repository="r", store=self.store
            )

    def test_a_name_that_is_not_text_is_a_type_error(self):
        with self.assertRaises(TypeError):
            kpm.select_profile(7, store=self.store)


class StoreTest(StoreTestCase):
    def test_the_store_knows_its_directory(self):
        self.assertEqual(self.store.path, self.directory)

    def test_a_closed_store_cannot_be_used(self):
        self.store.close()
        self.store.close()

        with self.assertRaises(ValueError):
            kpm.list_profiles(store=self.store)


if __name__ == "__main__":
    unittest.main()
