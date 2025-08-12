#![allow(dead_code, unused, unused_imports)]

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use rand::Rng;

use c_ffi::KVStore;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NodeState {
    Follower,
    Candidate,
    Leader,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub term: u64,
    pub index: u64,
    pub command: String, // "PUT" / "GET"
}

#[derive(Debug, Clone)]
pub struct RequestVoteArgs {
    pub term: u64,
    pub candidate_id: usize,
    pub last_log_index: u64,
    pub last_log_term: u64,
}

#[derive(Debug, Clone)]
pub struct RequestVoteReply {
    pub term: u64,
    pub vote_granted: bool,
}

#[derive(Debug, Clone)]
pub struct AppendEntriesArgs {
    pub term: u64,
    pub leader_id: usize,
    pub prev_log_index: u64,
    pub prev_log_term: u64,
    pub entries: Vec<LogEntry>,
    pub leader_commit: u64,
}

#[derive(Debug, Clone)]
pub struct AppendEntriesReply {
    pub term: u64,
    pub success: bool,
}

#[derive(Debug, Clone)]
pub enum RpcMessage {
    RequestVote(RequestVoteArgs, Sender<RequestVoteReply>),
    AppendEntries(AppendEntriesArgs, Sender<AppendEntriesReply>),
    ClientRequest(String, Sender<String>), // command/response channel crodie
}

pub struct PersistentState {
    pub current_term: u64,
    pub voted_for: Option<usize>,
    pub log: Vec<LogEntry>,
}

pub struct VolatileState {
    pub commit_index: u64,
    pub last_applied: u64,
}

pub struct LeaderState {
    pub next_index: Vec<u64>,
    pub match_index: Vec<u64>,
}

pub struct RaftNode {
    // stats
    pub id: usize,
    pub peers: Vec<usize>,
    pub state: NodeState,
    pub store: KVStore,
    
    pub persistent: PersistentState,
    
    pub volatile: VolatileState,

    pub leader_state: Option<LeaderState>,
    
    // coms
    pub inbox: Receiver<RpcMessage>,
    pub peer_senders: HashMap<usize, Sender<RpcMessage>>,
    
    // timin
    pub last_heartbeat: Instant,
    pub election_timeout: Duration,
}

impl RaftNode {
    pub fn new(
        id: usize,
        peers: Vec<usize>,
        store: KVStore,
        inbox: Receiver<RpcMessage>,
        peer_senders: HashMap<usize, Sender<RpcMessage>>,
    ) -> Self {
        let mut rng = rand::thread_rng();
        let election_timeout = Duration::from_millis(rng.gen_range(150..300));

        Self {
            id,
            peers,
            state: NodeState::Follower,
            store,
            persistent: PersistentState {
                current_term: 0,
                voted_for: None,
                log: vec![],
            },
            volatile: VolatileState {
                commit_index: 0,
                last_applied: 0,
            },
            leader_state: None,
            inbox,
            peer_senders,
            last_heartbeat: Instant::now(),
            election_timeout,
        }
    }

    pub fn run(&mut self) {
        loop {
            match self.state {
                NodeState::Follower  => self.run_follower(),
                NodeState::Candidate => self.run_candidate(),
                NodeState::Leader    => self.run_leader(),
            }
        }
    }

    fn run_follower(&mut self) {
        loop {
            // Check for election timeout
            if self.last_heartbeat.elapsed() > self.election_timeout {
                println!("Node {} election timeout, becoming candidate", self.id);
                self.convert_to_candidate();
                return;
            }

            // Handle incoming messages
            if let Ok(msg) = self.inbox.try_recv() {
                match msg {
                    RpcMessage::RequestVote(args, reply_tx) => {
                        let reply = self.handle_request_vote(args);
                        let _ = reply_tx.send(reply);
                    }
                    RpcMessage::AppendEntries(args, reply_tx) => {
                        let reply = self.handle_append_entries(args);
                        let _ = reply_tx.send(reply);
                        self.last_heartbeat = Instant::now();
                    }
                    RpcMessage::ClientRequest(_, reply_tx) => {
                        // Redirect to leader (if we know who it is)
                        let _ = reply_tx.send("Not leader".to_string());
                    }
                }
            }

            thread::sleep(Duration::from_millis(10));
        }
    }

    fn run_candidate(&mut self) {
        loop {}
    }

    fn run_leader(&mut self) {
        loop {}
    }

    fn convert_to_follower(&mut self) {
    fn convert_to_candidate(&mut self) {}
    fn convert_to_leader(&mut self) {}


    fn handle_request_vote(&mut self, args: RequestVoteArgs) -> RequestVoteReply {}
    fn handle_append_entries(&mut self, args: AppendEntriesArgs) -> AppendEntriesReply {} 
    fn handle_client_request(&mut self, command: String) -> String {}

    fn send_heartbeats(&mut self) {}

    fn apply_committed_entries(&mut self) {}

    fn reset_election_timeout(&mut self) {}
}


pub struct RaftCluster {}
