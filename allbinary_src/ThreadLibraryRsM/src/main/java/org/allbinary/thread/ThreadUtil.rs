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
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ThreadUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub JOIN: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ThreadUtil
impl crate::java::lang::JavaCycles::JavaTrace for ThreadUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static ThreadUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ThreadUtil>>>> = crate::JavaStatic::new(|| ThreadUtil::new());

impl ThreadUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    pub fn join_reference(thread: Option<Rc<RefCell<Thread>>>) {
        let Some(target) = thread else { return };
        let alive = target.borrow().alive.clone();
        if !alive.load(std::sync::atomic::Ordering::SeqCst) { return; }
        let utility = Self::getInstance().expect("null ThreadUtil");
        let (log, name) = { let util = utility.borrow(); (util.logUtil.clone(), util.JOIN.clone()) };
        jcall!(log).putF(String::from("Waiting for Thread To Join/End"), crate::java_into_object(String::from(std::any::type_name::<Self>())), name);
        if Thread::currentThread().is_some_and(|t| std::sync::Arc::ptr_eq(&t.borrow().alive, &alive)) { return; }
        while alive.load(std::sync::atomic::Ordering::SeqCst) { crate::java::lang::Thread::Thread::sleep(1); }
    }


    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            JOIN: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.JOIN = String::from("join");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ThreadUtil>>> {
        return ThreadUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn isRunning(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) -> bool {
        if !crate::java::lang::JavaSelf::java_is_null(&(thread)) && jcall!(thread).isAlive() {
            return true;
        } else {
            return false;
        }
    }
    

    // throws Exception
    pub fn join(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) {
        if { let singleton = (ThreadUtil::getInstance()).clone(); let argument = thread.clone(); if singleton.as_ref().is_some_and(|v| std::ptr::eq(v.as_ref().as_ptr() as *const Self, self as *const Self)) { self.isRunning(argument) } else { let result = jcall!(singleton).isRunning(argument); result } } {
            jcall!(self.logUtil).putF(String::from("Waiting for Thread To Join/End"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.JOIN.clone());
            jcall!(thread).join();
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ThreadUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            JOIN: String::new(),
        }
    }
}

