use ecaas_api_lambda_common::set_tracing_subscriber;
use event_handler::function_handler;
use lambda_runtime::{Error, run, service_fn};

mod event_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    set_tracing_subscriber()?;

    run(service_fn(function_handler)).await
}
