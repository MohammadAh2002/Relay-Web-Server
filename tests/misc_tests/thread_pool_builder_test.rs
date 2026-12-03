use relay_web_server::builders::thread_pool_builder::ThreadPool;
use std::sync::mpsc;
use std::time::Duration;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "Thread pool size must be greater than zero")]
    fn define_thread_pool_number_zero() {
        ThreadPool::new(0);
    }

    #[test]
    fn define_right_number_of_threads() {
        let pool: ThreadPool = ThreadPool::new(4);

        assert_eq!(pool.worker_count(), 4);
    }

    #[test]
    fn execute_runs_submitted_job() {
        let pool = ThreadPool::new(2);
        let (tx, rx) = mpsc::channel();

        pool.execute(move || {
            tx.send(42).unwrap();
        });

        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), 42);
    }

    #[test]
    fn execute_runs_multiple_jobs() {
        let pool = ThreadPool::new(2);
        let (tx, rx) = mpsc::channel();

        for value in 0..5 {
            let tx = tx.clone();
            pool.execute(move || {
                tx.send(value).unwrap();
            });
        }

        drop(tx);

        let mut results = Vec::new();
        for _ in 0..5 {
            results.push(rx.recv_timeout(Duration::from_secs(2)).unwrap());
        }
        results.sort_unstable();

        assert_eq!(results, vec![0, 1, 2, 3, 4]);
    }
}
