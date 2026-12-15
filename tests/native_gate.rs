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
