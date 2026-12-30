// Generated Code Do Not Modify
// package org.allbinary.thread
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::NullPriorityRunnable::NullPriorityRunnable;
use super::PriorityRunnable::PriorityRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ThreadObjectUtil {
    pub NULL_PRIORITY_RUNNABLE: Option<Rc<RefCell<dyn PriorityRunnable>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ThreadObjectUtil
impl crate::java::lang::JavaCycles::JavaTrace for ThreadObjectUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NULL_PRIORITY_RUNNABLE, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NULL_PRIORITY_RUNNABLE);
    }
}

pub static ThreadObjectUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ThreadObjectUtil>>>> = crate::JavaStatic::new(|| ThreadObjectUtil::new());

impl ThreadObjectUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            NULL_PRIORITY_RUNNABLE: None,
        };
        this.NULL_PRIORITY_RUNNABLE = NullPriorityRunnable::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::PriorityRunnable::PriorityRunnable>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::PriorityRunnable::PriorityRunnable>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ThreadObjectUtil>>> {
        return ThreadObjectUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn notifyObject(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        crate::java::lang::ObjectMonitor::notify();
    }
    

    // throws Exception
    pub fn waitObject(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        crate::java::lang::ObjectMonitor::wait();
    }
    

    // throws Exception
    pub fn waitObjectFor(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut delay: i64) {
        jcall!(TsUtil::getInstance()).waitFor(crate::java_into_object(anyType.clone()), delay.clone());
    }
    

    pub fn processThread(&mut self, mut runnable: Option<Rc<RefCell<dyn Runnable>>>) {
        let mut thread: Option<Rc<RefCell<Thread>>> = Thread::new1(runnable.clone());
        jcall!(thread).start();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            NULL_PRIORITY_RUNNABLE: None,
        }
    }
}

