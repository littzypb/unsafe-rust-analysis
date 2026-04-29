use dyn_future::DynFuture;

fn main() {
    // Dropping DynFuture triggers UB in Drop (mem::transmute on a dangling ref).
    let fut = DynFuture::new(async { 42u8 });
    drop(fut);
}