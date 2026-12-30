//! Purpose: A server that never stops naming tool pages is given up on.

use super::*;

/// Names another page of tools every time it is asked.
struct EndlessPages {
    asked: usize,
}

const PATIENCE: usize = 5_000;

impl RpcTransport for EndlessPages {
    fn post(&mut self, _: Option<&str>, body: &Value) -> Result<RpcResponse, McpRemoteError> {
        self.asked += 1;
        if self.asked == PATIENCE {
            return Err(McpRemoteError::Network("the test gave up".to_owned()));
        }
        let page = self.asked;
        if page > 2 {
            // After `initialize` (1) and its notification, which has no id.
            assert_eq!(body["id"], page - 1, "request ids stay consecutive");
        }
        ok_rpc(
            &format!(r#"{{"result":{{"tools":[{{"name":"t{page}"}}],"nextCursor":"p{page}"}}}}"#),
            None,
        )
    }
}

#[test]
fn endless_tool_pages_are_not_collected_forever() {
    let mut pages = EndlessPages { asked: 0 };

    let error = list_tools_with(&mut pages, &[]).expect_err("never complete");

    assert!(
        pages.asked < PATIENCE,
        "{} pages collected: {error}",
        pages.asked
    );
}
