// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::ThreadObjectUtil::ThreadObjectUtil;
use super::ThreadPool::ThreadPool;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PooledThread {
    pub base: Thread,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub threadObjectUtil: Option<Rc<RefCell<ThreadObjectUtil>>>,
    pub threadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>>,
    pub INTERRUPT_EXCEPTION: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PooledThread
impl crate::java::lang::JavaCycles::JavaTrace for PooledThread {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.threadObjectUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.threadPool, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.threadObjectUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.threadPool);
    }
}

impl Runnable for PooledThread {
    fn run(&mut self) { Self::run(self) }
}

impl PooledThread {
    

    pub fn new_struct(mut threadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(threadPool);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut threadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>>) {
        let this: &mut Self = self;
    this.base = Thread::new_struct1({ let java_argument = jcall!(threadPool).createName(); java_argument });
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.threadObjectUtil = ThreadObjectUtil::getInstance();
        this.INTERRUPT_EXCEPTION = String::from("Exit InterruptedException");
        // super(...) is in the struct literal above
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        this.threadPool = threadPool.clone();
    }

    pub fn new(mut threadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(threadPool);
        crate::java::lang::Thread::Thread::subclass(this)
    }
    

    pub fn run(&mut self) {
        jcall!(self.threadPool).threadStarted();
        loop {
            let mut task2: Option<Rc<RefCell<dyn Runnable>>> = ({ let java_field = jcall!(self.threadObjectUtil).NULL_PRIORITY_RUNNABLE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>);
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                task2 = { let java_value = ({ let pool = (self.threadPool).clone(); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::getTaskOnReference(pool.clone()) } else { let result = jcall!(pool).getTask(); result } }).clone(); java_value };
                if match (&task2, &({ let java_field = jcall!(self.threadPool).as_ThreadPool_mut().NULL_RUNNABLE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    return;
                }
                jcall!(self.threadPool).as_ThreadPool_mut().runningTask = true;
                jcall!(self.threadPool).startTask(task2.clone());
            })) {
                Ok(_) => {}
                Err(ex) => {
            let ex: String = crate::java::lang::Exception::java_panic_message(&ex);

                let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
                jcall!(logUtil).putF(self.INTERRUPT_EXCEPTION.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
                break;
                }
            }
            if match (&task2, &({ let java_field = jcall!(self.threadObjectUtil).NULL_PRIORITY_RUNNABLE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                break;
            }
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                jcall!(task2).run();
                jcall!(self.threadPool).completedTask(task2.clone());
                jcall!(self.threadPool).as_ThreadPool_mut().runningTask = false;
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
                { let java_receiver = logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonStrings).EXCEPTION_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(task2.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
                }
            }
        }
        jcall!(self.threadPool).threadStopped();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PooledThread Thread ");
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PooledThread Thread ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Thread::new_struct(),
            logUtil: None,
            commonStrings: None,
            threadObjectUtil: None,
            threadPool: None,
            INTERRUPT_EXCEPTION: String::new(),
        }
    }
}
impl std::ops::Deref for PooledThread {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PooledThread {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



