// As src/models/post.rs: factories create rows, and a set's insert is not a model write.
impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post { title: fake.word() })
    }
}

fn dedupe(seen: &mut std::collections::BTreeSet<String>, item: String) -> bool {
    seen.insert(item)
}
