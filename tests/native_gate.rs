use orion_core::{native_gate::*, Error, VERSION};
fn origin() -> &'static str { if cfg!(target_os="windows") { WINDOWS_URL } else { UNIX_URL } }
#[test] fn exact_origin() { assert!(trusted_url(origin())); for x in ["https://evil.example/", "orion://localhost.evil/", "orion://localhost/path", "orion://localhost/?q=1", "about:blank", "data:text/html,hi", ""] { assert!(!trusted_url(x)); } }
#[test] fn allow_read_only() { let mut g=Gate::default(); assert_eq!(g.invoke(origin(),"v1:ping",0),Ok("pong")); assert_eq!(g.invoke(origin(),"v1:app.version",0),Ok(VERSION)); }
#[test] fn reject_external() { assert_eq!(Gate::default().invoke("https://evil.example/","v1:ping",0),Err(Error::Denied)); }
#[test] fn reject_unknown() { assert_eq!(Gate::default().invoke(origin(),"v1:shell.exec",0),Err(Error::Invalid)); }
#[test] fn reject_oversize() { assert_eq!(Gate::default().invoke(origin(),&"x".repeat(65),0),Err(Error::Oversize)); }
#[test] fn rate_limit() { let mut g=Gate::default(); for _ in 0..MAX_PER_SECOND { assert_eq!(g.invoke(origin(),"v1:ping",0),Ok("pong")); } assert_eq!(g.invoke(origin(),"v1:ping",0),Err(Error::Denied)); assert_eq!(g.invoke(origin(),"v1:ping",1),Ok("pong")); }
#[test] fn invalid_consumes_budget() { let mut g=Gate::default(); for _ in 0..MAX_PER_SECOND { let _=g.invoke("evil","bad",0); } assert_eq!(g.invoke(origin(),"v1:ping",0),Err(Error::Denied)); }
#[test] fn reject_clock_regression() { let mut g=Gate::default(); assert!(g.invoke(origin(),"v1:ping",5).is_ok()); assert_eq!(g.invoke(origin(),"v1:ping",4),Err(Error::Denied)); }

#[test] fn event_budget_deduplicates() { let q=EventBudget::default(); assert!(q.claim(0)); for _ in 0..10000 { assert!(!q.claim(0)); } }
#[test] fn event_budget_all_slots() { let q=EventBudget::default(); for i in 0..8 { assert!(q.claim(i)); } for i in 0..8 { assert!(!q.claim(i)); } }
#[test] fn event_budget_rejects_bad_slot() { let q=EventBudget::default(); assert!(!q.claim(8)); assert!(!q.claim(255)); assert!(q.claim(0)); }
#[test] fn event_budget_view_local() { let a=EventBudget::default(); let b=EventBudget::default(); assert!(a.claim(2)); assert!(b.claim(2)); }
#[test] fn smoke_admission_shares_rate() { let mut g=Gate::default(); for _ in 0..8 { assert!(g.admit(origin(),"v1:smoke.dom",0).is_ok()); } assert_eq!(g.invoke(origin(),"v1:ping",0),Err(Error::Denied)); }
#[test] fn smoke_admission_checks_origin_and_size() { let mut g=Gate::default(); assert_eq!(g.admit("evil","v1:smoke.dom",0),Err(Error::Denied)); assert_eq!(g.admit(origin(),&"x".repeat(65),0),Err(Error::Oversize)); }

#[test]
fn shared_budget_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<EventBudget>();
}
#[test]
fn concurrent_claim_has_exactly_one_winner() {
    use std::sync::{Arc, Barrier};
    let budget = Arc::new(EventBudget::default());
    let barrier = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8).map(|_| {
        let q = Arc::clone(&budget);
        let b = Arc::clone(&barrier);
        std::thread::spawn(move || { b.wait(); q.claim(3) })
    }).collect();
    assert_eq!(handles.into_iter().map(|h| h.join().unwrap() as usize).sum::<usize>(), 1);
}
#[test]
fn concurrent_distinct_slots_have_no_lost_updates() {
    let budget = std::sync::Arc::new(EventBudget::default());
    let handles: Vec<_> = (0..8).map(|i| {
        let q = budget.clone();
        std::thread::spawn(move || q.claim(i))
    }).collect();
    for h in handles { assert!(h.join().unwrap()); }
    for i in 0..8 { assert!(!budget.claim(i)); }
}

#[test]
fn resource_root_only() { assert!(trusted_resource(UNIX_URL,true)); assert!(!trusted_resource(WINDOWS_URL,true)); }
#[test]
fn resource_requires_get() { assert!(!trusted_resource(UNIX_URL,false)); }
#[test]
fn resource_rejects_noncanonical_paths() {
    for x in ["orion://localhost/blocked-frame","orion://localhost/?q=1","orion://localhost.evil/","orion://localhost:80/","orion://localhost/%2e","orion://user@localhost/","https://orion.localhost/","orion://localhost/#fragment"] { assert!(!trusted_resource(x,true),"{x}"); }
}
#[test]
fn resource_policy_does_not_widen_ipc() {
    let other=if cfg!(target_os="windows") { UNIX_URL } else { WINDOWS_URL };
    assert_eq!(Gate::default().invoke(other,"v1:ping",0),Err(Error::Denied));
}
