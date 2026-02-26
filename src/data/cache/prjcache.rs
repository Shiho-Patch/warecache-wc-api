use crate::prjs;
use crate::data::FuzzySearch;
use super::cache::{self, RemoteConnection};
use crate::api;
use serde::{Serialize, Deserialize};


impl cache::IntoItem<i64> for prjs::Prj {
    fn into_item(&self) -> cache::Item<i64, Self> {
        cache::Item{
            key: self.ipn,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrjCache(cache::Cache<i64, prjs::Prj>);

impl PrjCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }
}

impl std::ops::Deref for PrjCache {
    type Target = cache::Cache<i64, prjs::Prj>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for PrjCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<i64, prjs::Prj> for PrjCache {
    fn init_remote( self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all projects */
        let mut prj_vec = match api::prj::get_all(config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] prjcache init_remote: get_all failed: {}", e);
                return false;
            }
        };

        /* Fetch versions for each project */
        for prj in prj_vec.iter_mut() {
            if let Ok(versions) = api::prj::get_all_versions(config, token, prj.ipn) {
                /* get_all_versions returns lightweight versions without boms/sub_projects,
                 * so fetch each version individually to get full details */
                let mut full_versions = Vec::new();
                for ver in &versions {
                    match api::prj::get_version(config, token, prj.ipn, &ver.version) {
                        Ok(full_ver) => full_versions.push(full_ver),
                        Err(_) => full_versions.push(ver.clone()),
                    }
                }
                prj.versions = full_versions;
            }
        }

        /* Add to cache */
        self.add_vec(&prj_vec)
    }

    fn add_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &prjs::Prj ) -> Option<i64> {
        /* Check if project exists in server first */
        if *key != 0 && api::prj::check_exists(config, token, *key) {
            /* Part already exists, don't make a new one */
            return None;
        }

        /* Add to server to ensure that the project is added properly, and the correct ipn is given */
        let new_prj = match api::prj::new(config, token, value) {
            Ok(p) => p,
            Err(e) => {
                /* If project already exists on server, fetch it and add to local cache */
                if e.contains("Project already exists") {
                    match api::prj::get_all(config, token) {
                        Ok(prjs) => {
                            /* Try exact name match first, then fall back to first project */
                            let existing = prjs.iter()
                                .find(|p| p.name == value.name)
                                .or_else(|| prjs.first());
                            if let Some(found) = existing {
                                /* get_all returns projects without versions; fetch them */
                                let mut full = found.clone();
                                if let Ok(versions) = api::prj::get_all_versions(config, token, full.ipn) {
                                    let mut full_versions = Vec::new();
                                    for ver in &versions {
                                        match api::prj::get_version(config, token, full.ipn, &ver.version) {
                                            Ok(full_ver) => full_versions.push(full_ver),
                                            Err(_) => full_versions.push(ver.clone()),
                                        }
                                    }
                                    full.versions = full_versions;
                                }
                                if !self.add(&full.ipn, &full) {
                                    self.edit(&full.ipn, &full);
                                }
                                return Some(full.ipn);
                            }
                        },
                        Err(fetch_err) => {
                            eprintln!("[wc-api] prjcache add_remote: failed to fetch existing projects: {}", fetch_err);
                            return None;
                        }
                    }
                }
                eprintln!("[wc-api] prjcache add_remote failed: {}", e);
                return None;
            }
        };

        if !self.add(&new_prj.ipn, &new_prj) {
            return None;
        }
        else {
            return Some(new_prj.ipn);
        }
    }

    fn add_vec_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<prjs::Prj> ) -> bool {
        /* If vector is empty, return false as no items were added */
        if items.is_empty() {
            return false;
        }

        for prj in items.iter() {
            if self.add_remote(config, token, &prj.ipn, &prj).is_none() {
                /* Cut short early if any failures occur */
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64) -> bool {
        match api::prj::get(config, token, *key) {
            Ok(v) => {
                return self.add(&v.ipn, &v)
            }
            Err(_) => return false
        }
    }

    fn edit_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* Get local copy to send to remote */
        let local_prj = match self.get_value(key) {
            Some(v) => v.clone(),
            None => return false
        };

        match api::prj::edit(config, token, &local_prj) {
            Ok(v) => return v,
            Err(_) => return false
        }
    }

    fn update_local(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* Get remote project */
        let remote_prj = match api::prj::get(config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Edit local copy with remote info */
        self.edit(key, &remote_prj)
    }

    fn rm_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* First try removing from remote */
        match api::prj::rm(config, token, *key) {
            Ok(_) => {
                /* Was able to remove, should remove from local as well */
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let mut all = match api::prj::get_all(config, token) {
            Ok(v) => v,
            Err(_) => {
                /* Ignore error */
                return self;
            }
        };

        /* Fetch versions for each project */
        for prj in all.iter_mut() {
            if let Ok(versions) = api::prj::get_all_versions(config, token, prj.ipn) {
                let mut full_versions = Vec::new();
                for ver in &versions {
                    match api::prj::get_version(config, token, prj.ipn, &ver.version) {
                        Ok(full_ver) => full_versions.push(full_ver),
                        Err(_) => full_versions.push(ver.clone()),
                    }
                }
                prj.versions = full_versions;
            }
        }

        for item in all {
            if self.exists(&item.ipn) {
                let local = self.get_value(&item.ipn).unwrap();
                /* Only update local if remote is newer */
                if item != *local && item.time_modified > local.time_modified {
                    self.edit(&item.ipn, &item);
                }
            }
            else {
                self.add(&item.ipn, &item);
            }
        }

        return self;
    }

}

impl PrjCache {

    pub fn get_toplevel_ipns( self: &Self ) -> Vec<i64> {
        use std::{collections::BTreeSet, iter::FromIterator};
        let mut ipns: Vec<i64> = self.keys().clone();
        let mut subprj_ipns: Vec<i64> = vec![];
        for prj in self.values() {
            if let Some(ver) = prj.get_latest_ver() {
                for subprj in ver.subprjs {
                    subprj_ipns.push(subprj.ipn as i64);
                }
            }
        }

        let to_remove = BTreeSet::from_iter(subprj_ipns);
        ipns.retain(|x| !to_remove.contains(x));
        return ipns;
    }

    pub fn get_non_toplevel_ipns( self: &Self ) -> Vec<i64> {
        use std::{collections::BTreeSet, iter::FromIterator};
        let top_ipns = BTreeSet::from_iter(self.get_toplevel_ipns());
        let mut ipns = self.keys();
        ipns.retain(|x| !top_ipns.contains(x));
        return ipns;
    }

    pub fn get_toplevel_prjs( self: &Self ) -> Vec<prjs::Prj> {
        let mut all: Vec<prjs::Prj> = Vec::new();
        let top_ipns = Self::get_toplevel_ipns(self);

        for ipn in top_ipns {
            all.push(self.get_value(&ipn).unwrap().clone());
        }

        return all;
    }

    pub fn get_non_toplevel_prjs( self: &Self ) -> Vec<prjs::Prj> {
        let mut all: Vec<prjs::Prj> = Vec::new();
        let top_ipns = Self::get_non_toplevel_ipns(self);

        for ipn in top_ipns {
            all.push(self.get_value(&ipn).unwrap().clone());
        }

        return all;
    }

    pub fn add_version_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &prjs::PrjVersion) -> bool {
        /* Check if project exists in server first */
        if *key != 0 && !api::prj::check_exists(config, token, *key) {
            /* Project doesn't exist on the remote; need to create entire new project */
            return false;
        }

        /* Check if found locally */
        if ! self.exists(key) {
            /* Was not found locally, updating from remote */
            if !self.get_remote(config, token, key) {
                /* Somehow was not able to get from the remote */
                return false;
            }
        }

        /* Send version to server and get back the created version */
        let created_version = match api::prj::new_version(config, token, &value, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Add the server-returned version to the local project */
        let mut local_prj = match self.get_value(key) {
            Some(v) => v.clone(),
            None => return false
        };
        local_prj.add_ver(created_version);

        return self.edit(key, &local_prj)

    }

    pub fn rm_version_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &str) -> bool {
        /* Check if project exists in server first */
        if *key != 0 && !api::prj::check_exists(config, token, *key) {
            /* Project doesn't exist on the remote; need to create entire new project */
            return false;
        }

        /* Check if found locally */
        if ! self.exists(key) {
            /* Was not found locally, updating from remote */
            if !self.get_remote(config, token, key) {
                /* Somehow was not able to get from the remote */
                return false;
            }
        }

        /* Remove project version from remote */
        let updated_prj = match api::prj::rm_version(config, token, *key, value) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Retrieved updated project, edit local cache */
        return self.edit(key, &updated_prj)

    }

}


/// Search field structs
///

pub struct PrjName<'a>(&'a str);

impl<'a> From<&'a str> for PrjName<'a> {
    fn from(value: &'a str) -> Self {
        PrjName{
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for PrjName<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}


pub struct PrjPn<'a>(&'a str);
impl<'a> From<&'a str> for PrjPn<'a> {
    fn from(value: &'a str) -> Self {
        PrjPn{
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for PrjPn<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}

// pub struct PrjVersion<'a>(&'a str);
// impl<'a> From<&'a str> for PrjVersion<'a> {
//     fn from(value: &'a str) -> Self {
//         PrjVersion{
//             0: &value
//         }
//     }
// }

// impl<'a> Into<&'a str> for PrjVersion<'a> {
//     fn into(self) -> &'a str {
//         self.0
//     }
// }

/// Search for project name
impl FuzzySearch<PrjName<'_>, prjs::Prj> for PrjCache {
    fn search( self: &Self, query: &PrjName ) -> Vec<prjs::Prj> {
        self.values().iter()
            .filter(|x| x.name.contains(&query.0))
            .map(|x| x.clone())
            .collect::<Vec<prjs::Prj>>()
    }
}

/// Search for project part number
impl FuzzySearch<PrjPn<'_>, prjs::Prj> for PrjCache {
    fn search( self: &Self, query: &PrjPn ) -> Vec<prjs::Prj> {
        self.values().iter()
            .filter(|x| x.pn.contains(&query.0))
            .map(|x| x.clone())
            .collect::<Vec<prjs::Prj>>()
    }
}

// /// Search for project version
// impl FuzzySearch<PrjVersion<'_>, prjs::Prj> for PrjCache {
//     fn search( self: &Self, query: &PrjVersion ) -> Vec<prjs::Prj> {
//         self.values().iter()
//             .filter(|x| x.name.contains(&query.0))
//             .map(|x| x.clone())
//             .collect::<Vec<prjs::Prj>>()
//     }
// }
