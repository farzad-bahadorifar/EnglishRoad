use rusqlite::{Connection, OptionalExtension, Result, TransactionBehavior};
use serde_json::{json, Value};

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001.sql"),
    include_str!("../migrations/002.sql"),
    include_str!("../migrations/003.sql"),
    include_str!("../migrations/004.sql"),
];

pub fn migrate(db: &mut Connection) -> Result<()> {
    db.execute_batch("PRAGMA foreign_keys=ON;")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL)")?;
    let versions = tx
        .prepare("SELECT version FROM schema_migrations ORDER BY version")?
        .query_map([], |r| r.get::<_, i64>(0))?
        .collect::<Result<Vec<_>>>()?;
    if versions.len() > MIGRATIONS.len() || !versions.iter().copied().eq(1..=versions.len() as i64)
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(versions.len()) {
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT INTO schema_migrations VALUES(?,CURRENT_TIMESTAMP)",
            [index as i64 + 1],
        )?;
    }
    tx.commit()
}

pub fn state(db: &Connection) -> Result<Value> {
    let mut data = db.query_row(
        "SELECT last_tab,last_source_id,last_segment_index,
 CASE WHEN last_practice_date=date('now','localtime') THEN today_practiced_sec ELSE 0 END,
 settings_json, EXISTS(SELECT 1 FROM audio_sources), EXISTS(SELECT 1 FROM voice_sessions),
 (SELECT count(*) FROM anki_queue WHERE sync_status='pending'),last_practice_date
 FROM app_state WHERE id=1",
        [],
        |r| {
            Ok(json!({
            "lastTab":r.get::<_,Option<String>>(0)?,
            "lastSourceId":r.get::<_,Option<i64>>(1)?,
            "lastSegmentIndex":r.get::<_,Option<i64>>(2)?,
            "todaySeconds":r.get::<_,i64>(3)?,
            "settingsJson":r.get::<_,String>(4)?,
            "hasSources":r.get::<_,bool>(5)?,
            "hasSessions":r.get::<_,bool>(6)?,
            "pending":r.get::<_,i64>(7)?,
            "lastPracticeDate":r.get::<_,Option<String>>(8)?
            }))
        },
    )?;
    let mut sources = db.prepare("SELECT id,title FROM audio_sources ORDER BY title,id")?;
    data["sources"] = Value::Array(
        sources
            .query_map([], |r| {
                Ok(json!({"id":r.get::<_,i64>(0)?,"title":r.get::<_,String>(1)?}))
            })?
            .collect::<Result<_>>()?,
    );
    data["segment"]=db.query_row("SELECT s.title,g.seq_index,g.transcript,s.id,g.start_ms,g.end_ms,s.transcript_source,(SELECT count(*) FROM audio_segments WHERE source_id=s.id),g.id,coalesce((SELECT length(pcm)/32 FROM shadow_takes WHERE segment_id=g.id),0),q.id,q.note,q.sync_status FROM audio_sources s
 JOIN app_state a ON s.id=coalesce(a.last_source_id,(SELECT min(id) FROM audio_sources))
 LEFT JOIN audio_segments g ON g.source_id=s.id AND g.seq_index=coalesce(a.last_segment_index,0) LEFT JOIN anki_queue q ON q.segment_id=g.id",[],|r| Ok(json!({
  "source":r.get::<_,i64>(3)?, "start":r.get::<_,Option<i64>>(4)?, "end":r.get::<_,Option<i64>>(5)?,
 "cardId":r.get::<_,Option<i64>>(10)?, "note":r.get::<_,Option<String>>(11)?, "status":r.get::<_,Option<String>>(12)?, "id":r.get::<_,Option<i64>>(8)?, "takeMs":r.get::<_,i64>(9)?, "format":r.get::<_,String>(6)?, "total":r.get::<_,i64>(7)?,
 "title":r.get::<_,String>(0)?,"index":r.get::<_,Option<i64>>(1)?,"text":r.get::<_,Option<String>>(2)?
 }))).optional()?.unwrap_or(Value::Null);
    let mut queue=db.prepare("SELECT q.id,q.origin,q.back_text,q.note,q.sync_status,s.title,g.seq_index,q.native_pcm IS NOT NULL
      FROM anki_queue q LEFT JOIN audio_segments g ON g.id=q.segment_id
      LEFT JOIN audio_sources s ON s.id=g.source_id WHERE q.sync_status IN ('pending','imported')
      ORDER BY q.id DESC")?;
    data["cards"] = Value::Array(
        queue
            .query_map([], |r| {
                Ok(json!({
                    "id":r.get::<_,i64>(0)?,"origin":r.get::<_,String>(1)?,
                    "text":r.get::<_,Option<String>>(2)?,"note":r.get::<_,Option<String>>(3)?,
                    "status":r.get::<_,String>(4)?,"title":r.get::<_,Option<String>>(5)?,
                    "index":r.get::<_,Option<i64>>(6)?,"audio":r.get::<_,bool>(7)?
                }))
            })?
            .collect::<Result<_>>()?,
    );
    Ok(data)
}

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Patch {
    last_tab: Option<String>,
    last_source_id: Option<i64>,
    last_segment_index: Option<i64>,
    settings_json: Option<String>,
}

pub fn update(db: &Connection, p: Patch) -> Result<()> {
    if db.execute("UPDATE app_state SET last_tab=coalesce(?1,last_tab),
 last_segment_index=coalesce(?3,CASE WHEN ?2 IS NOT NULL AND ?2 IS NOT last_source_id THEN coalesce((SELECT seq_index FROM episode_positions WHERE source_id=?2),0) ELSE last_segment_index END),
 last_source_id=coalesce(?2,last_source_id),settings_json=coalesce(?4,settings_json)
 WHERE id=1 AND (?2 IS NULL OR EXISTS(SELECT 1 FROM audio_sources WHERE id=?2)) AND (?3 IS NULL OR EXISTS(SELECT 1 FROM audio_segments WHERE source_id=coalesce(?2,last_source_id) AND seq_index=?3))",
 rusqlite::params![p.last_tab,p.last_source_id,p.last_segment_index,p.settings_json])?!=1{return Err(rusqlite::Error::QueryReturnedNoRows)}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fresh() -> Connection {
        let mut c = Connection::open_in_memory().unwrap();
        migrate(&mut c).unwrap();
        c
    }
    #[test]
    fn creates_practice_tables() {
        let c = fresh();
        for table in [
            "shadow_takes",
            "episode_positions",
            "schema_migrations",
            "app_state",
            "audio_sources",
            "audio_segments",
            "anki_queue",
            "voice_sessions",
        ] {
            c.prepare(&format!("SELECT * FROM {table}")).unwrap();
        }
        assert_eq!(state(&c).unwrap()["hasSessions"], false);
    }
    #[test]
    fn replay_preserves_resume() {
        let mut c = fresh();
        c.execute_batch("INSERT INTO audio_sources(folder_path,file_path,title,indexed_at) VALUES('sample','sample.wav','Sample',CURRENT_TIMESTAMP);
 INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,transcript,created_at) VALUES(1,3,200,500,'Hello',CURRENT_TIMESTAMP)").unwrap();
        update(
            &c,
            Patch {
                last_source_id: Some(1),
                last_segment_index: Some(3),
                ..Default::default()
            },
        )
        .unwrap();
        update(
            &c,
            Patch {
                last_tab: Some("shadowing".into()),
                ..Default::default()
            },
        )
        .unwrap();
        migrate(&mut c).unwrap();
        assert_eq!(state(&c).unwrap()["segment"]["text"], "Hello");
        assert_eq!(
            c.query_row("SELECT count(*) FROM schema_migrations", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            MIGRATIONS.len() as i64
        );
        c.execute("DELETE FROM audio_sources", []).unwrap();
        assert_eq!(
            c.query_row("SELECT count(*) FROM audio_segments", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    #[test]
    fn rejects_orphans() {
        assert!(fresh().execute("INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,created_at) VALUES(4,0,0,1,CURRENT_TIMESTAMP)",[]).is_err());
    }
    #[test]
    fn singleton() {
        let c = fresh();
        for id in [1, 2] {
            assert!(c
                .execute("INSERT INTO app_state(id) VALUES(?)", [id])
                .is_err());
        }
    }
    #[test]
    fn rejects_future_schema() {
        let mut c = fresh();
        c.execute(
            "INSERT INTO schema_migrations VALUES(99,CURRENT_TIMESTAMP)",
            [],
        )
        .unwrap();
        assert!(migrate(&mut c).is_err());
    }
    #[test]
    fn requires_audio_front() {
        assert!(fresh().execute("INSERT INTO anki_queue(origin,card_type,front_text,created_at) VALUES('shadowing','audio','Answer',CURRENT_TIMESTAMP)",[]).is_err());
    }

    #[test]
    fn upgrade_preserves_each_episode_across_reopen() {
        let path = std::env::temp_dir().join(format!(
            "er-resume-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut c = Connection::open(&path).unwrap();
        c.execute_batch(MIGRATIONS[0]).unwrap();
        c.execute_batch("CREATE TABLE schema_migrations(version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);
        INSERT INTO schema_migrations VALUES(1,CURRENT_TIMESTAMP);
        INSERT INTO audio_sources(folder_path,file_path,title,indexed_at) VALUES('a','1','A','now'),('a','2','B','now');
        INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,created_at) VALUES(1,0,0,500,'now'),(1,1,500,900,'now'),(2,0,0,900,'now');
        UPDATE app_state SET last_tab='shadowing',last_source_id=1,last_segment_index=1").unwrap();
        migrate(&mut c).unwrap();
        let select = |id| Patch {
            last_source_id: Some(id),
            ..Default::default()
        };
        update(&c, select(2)).unwrap();
        assert_eq!(state(&c).unwrap()["segment"]["index"], 0);
        drop(c);
        let mut c = Connection::open(&path).unwrap();
        migrate(&mut c).unwrap();
        assert_eq!(state(&c).unwrap()["segment"]["source"], 2);
        update(&c, select(1)).unwrap();
        assert_eq!(state(&c).unwrap()["segment"]["index"], 1);
        drop(c);
        std::fs::remove_file(path).unwrap();
    }
}
