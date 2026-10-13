//! `ctxm --porcelain serve`: the address is a `serving` record after the `library` record, its
//! fields escaped as every record's are, and the token in it opens the API (TSK-047).

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::Served;

fn library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rust", "");
    sandbox.commit();
    sandbox
}

#[test]
fn porcelain_prints_the_library_then_a_serving_record() {
    let sandbox = library();
    let (server, records) = Served::start_porcelain(&sandbox);

    let library = format!("library\tenvironment\t{}", sandbox.library.path().display());
    assert_eq!(records[0], library);
    let serving = format!(
        "serving\t{}\t{}\t{}",
        server.address(),
        server.port,
        server.token
    );
    assert_eq!(records[1], serving);
    assert_eq!(server.token.len(), 64);
}

#[test]
fn the_token_of_the_serving_record_opens_the_api() {
    let sandbox = library();
    let (server, _) = Served::start_porcelain(&sandbox);

    let reply = server.get("/templates");

    assert_eq!(reply.status, 200, "{}", reply.text());
    assert!(reply.text().contains("\"rust\""), "{}", reply.text());
}
