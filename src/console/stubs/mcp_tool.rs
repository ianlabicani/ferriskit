#[derive(Deserialize, Validate)]
pub struct SendInvoiceInput {}

pub struct SendInvoice;

impl Tool for SendInvoice {
    type Caller = Member;
    type Input = SendInvoiceInput;
    type Output = SendInvoiceResult;

    const NAME: &'static str = "send_invoice";
    const TITLE: &'static str = "Send invoice";
    const DESCRIPTION: &'static str = "What it does, for the AI client. Asks for confirmation first.";
    const EFFECT: Effect = Effect::Consequential;

    fn input() -> Value {
        json!({})
    }

    fn output() -> Value {
        json!({ "id": { "type": "string", "format": "uuid" } })
    }

    async fn authorize(_: &Member) -> laravel::Result<()> {
        todo!("ask the policy whether the caller may use SendInvoice")
    }

    async fn handle(_: &Member, _: SendInvoiceInput) -> laravel::Result<SendInvoiceResult> {
        todo!("call the Action or Query SendInvoice is for")
    }
}
