//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.thread
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use super::ThreadPool::ThreadPool;
use super::PriorityRunnable::PriorityRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//This is mainly for network communications.
pub struct PathFindingThreadPool {
    pub base: ThreadPool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PathFindingThreadPool
impl crate::java::lang::JavaCycles::JavaTrace for PathFindingThreadPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static PathFindingThreadPool_instance: crate::JavaStatic<Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>>> = crate::JavaStatic::new(|| PathFindingThreadPool::new(String::from("PathFinding"), 1, 1).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>));

impl PathFindingThreadPool {
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>> {
        return PathFindingThreadPool_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct(mut poolName: String, mut numThreads: i32, mut priority: i32) -> Self {
        let mut this = Self {
            base: ThreadPool::new_struct(poolName.clone(), numThreads.clone(), crate::org::allbinary::thread::ThreadPool::ThreadPool_NORMAL_PRIORITY.with(Clone::clone).clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut poolName: String, mut numThreads: i32, mut priority: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(poolName, numThreads, priority)))))
    }
    

    pub fn runTaskWithPriority(&mut self, mut task: Option<Rc<RefCell<dyn PriorityRunnable>>>) {
        { let java_arguments = (task.clone(),); self.base.runTaskWithPriority(java_arguments.0) };
    }
    

    pub fn runTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
        { let java_arguments = (task.clone(),); self.base.runTask(java_arguments.0) };
    }
    

    pub fn startTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
    }
    

    pub fn completedTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PathFindingThreadPool ThreadPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PathFindingThreadPool ThreadPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ThreadPool::default_struct(),
        }
    }
}
impl std::ops::Deref for PathFindingThreadPool {
    type Target = ThreadPool;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PathFindingThreadPool {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn for PathFindingThreadPool {
    fn as_ThreadPool(&self) -> &crate::org::allbinary::thread::ThreadPool::ThreadPool { &self.base }
    fn as_ThreadPool_mut(&mut self) -> &mut crate::org::allbinary::thread::ThreadPool::ThreadPool { &mut self.base }
    fn runTaskWithPriority(&mut self, mut task: Option<Rc<RefCell<dyn PriorityRunnable>>>) { Self::runTaskWithPriority(self, task) }
    fn runTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) { Self::runTask(self, task) }
    fn startTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) { Self::startTask(self, task) }
    fn completedTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) { Self::completedTask(self, task) }
}


