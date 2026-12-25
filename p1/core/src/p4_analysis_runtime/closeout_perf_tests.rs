// Uses the ordinary member SQLCipher archive, native authorization/transport and synthetic
// loopback only. Results are per machine; this opt-in probe does not claim provider/UI latency.
#[test]
#[ignore = "explicit performance probe; synthetic account and loopback only"]
fn pre_p5_perf_recent_report_and_analysis_transport() -> Result<()> {
    use crate::pre_p5_perf::{first_response, report, N};
    use std::sync::mpsc::{channel, sync_channel};
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probe)?;
    let ok = || Ok(());
    let (mut firsts, mut totals) = (Vec::new(), Vec::new());
    for seq in 1..=N {
        let p = f.prep(&r, &probe)?;
        let server = serve(&f.listener, facts_reply(&p), || {
            thread::sleep(Duration::from_millis(4))
        });
        let begin = Instant::now();
        let (res, first) = first_response(|| f.start_job(&r, &probe, &p, yes()));
        let result = res?;
        r.validate_delivery(&f.a, &probe, &f.token, &p.task_id, &result, &r1, &ok)?;
        let total = begin.elapsed();
        firsts.push(first.duration_since(begin));
        totals.push(total);
        assert!(firsts.last().unwrap() <= totals.last().unwrap());
        let (_, body) = server.join().unwrap();
        assert_eq!(body, p.payload_json.as_bytes());
        assert_eq!(
            r.save_analysis(
                &mut f.a.lock().unwrap(),
                &probe,
                &f.token,
                &p.task_id,
                &r1,
                &ok
            )?,
            seq as i64
        );
    }
    let report_open = |token: &str| -> Result<Duration> {
        let start = Instant::now();
        let mut a = f.a.lock().unwrap();
        let page = r.analysis_history(&mut a, token, 0)?;
        assert_eq!(page.as_array().unwrap().len(), 20);
        let seq = page[0]["seq"].as_i64().unwrap();
        assert_eq!(seq, N as i64);
        let detail = r.analysis_detail(&mut a, token, seq, None, &r1, &ok)?;
        assert_eq!(
            detail["report"]["result"]["observations"][0]["value"],
            "3.40"
        );
        assert!(
            detail["report"]["sourcesCurrent"] == true
                && detail["report"]["referenceCurrent"] == true
        );
        assert!(!serde_json::to_vec(&detail).unwrap().is_empty());
        Ok(start.elapsed())
    };
    report_open(&f.token)?;
    let mut warm = Vec::new();
    for _ in 0..N {
        warm.push(report_open(&f.token)?);
    }
    let (mut cancel_ack, mut cancel_stop) = (Vec::new(), Vec::new());
    for _ in 0..N {
        let p = f.prep(&r, &probe)?;
        let (reached_tx, reached_rx) = sync_channel(1);
        let (release_tx, release_rx) = channel();
        let server = serve(&f.listener, facts_reply(&p), move || {
            reached_tx.send(()).unwrap();
            // Even on a failed assertion the fixture cannot leave a permanent blocked worker.
            let _ = release_rx.recv_timeout(Duration::from_secs(4));
        });
        let (ack, stop) = thread::scope(|scope| -> Result<_> {
            let worker = scope.spawn(|| f.start_job(&r, &probe, &p, yes()));
            reached_rx
                .recv_timeout(Duration::from_secs(8))
                .expect("fixture did not receive request");
            let start = Instant::now();
            r.cancel(&f.a, &f.token, &p.task_id)?;
            let ack = start.elapsed();
            assert!(worker.join().unwrap().is_err());
            let stopped = start.elapsed();
            release_tx
                .send(())
                .expect("worker stopped before fixture timeout");
            Ok((ack, stopped))
        })?;
        server.join().unwrap();
        cancel_ack.push(ack);
        cancel_stop.push(stop);
        f.no_http();
        assert!(r
            .save_analysis(
                &mut f.a.lock().unwrap(),
                &probe,
                &f.token,
                &p.task_id,
                &r1,
                &ok
            )
            .is_err());
    }
    let mut reopen = Vec::new();
    let mut token = f.token.clone();
    for _ in 0..N {
        token = {
            let mut a = f.a.lock().unwrap();
            let menu = a.leave(&token)?;
            a.enter(&menu.token, &f.member)?.token
        };
        // Unlock/re-enter deliberately excluded: there is no UI/auth timing claim.
        reopen.push(report_open(&token)?);
    }
    let warm95 = report("ai_recent_page_and_detail_30", &warm);
    let reopen95 = report("ai_recent_after_reentry_30", &reopen);
    report("ai_send_to_first_client_read", &firsts);
    report("ai_send_to_validated_delivery", &totals);
    report("ai_cancel_to_ack", &cancel_ack);
    report("ai_cancel_to_worker_stopped", &cancel_stop);
    assert!(warm95 <= Duration::from_millis(300) && reopen95 <= Duration::from_millis(300));
    Ok(())
}
