//! Prints the signed-in avatar-fetch reply (read-only).
fn main() {
    let c = bloxstudio_account::Client::open(bloxstudio_account::AccountConfig::load().unwrap()).unwrap();
    let (st, t) = c.session.get(&bloxstudio_account::avatar::avatar_fetch_url(0, c.user_id())).unwrap();
    println!("{st} {t}");
}
