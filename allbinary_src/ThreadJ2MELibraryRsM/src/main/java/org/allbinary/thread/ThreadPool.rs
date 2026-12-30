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
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::NullRunnable::NullRunnable;
use super::ThreadPoolStrings::ThreadPoolStrings;
use super::ThreadObjectUtil::ThreadObjectUtil;
use super::PooledThread::PooledThread;
use super::PriorityRunnable::PriorityRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ThreadPool {
    pub lockObject: Option<Rc<RefCell<Box<dyn std::any::Any>>>>,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub NULL_RUNNABLE: Option<Rc<RefCell<NullRunnable>>>,
    pub threadPoolStrings: Option<Rc<RefCell<ThreadPoolStrings>>>,
    pub threadObjectUtil: Option<Rc<RefCell<ThreadObjectUtil>>>,
    pub poolName: String,
    pub priority: i32,
    pub isAlive: bool,
    pub taskQueue: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub threadID: i32,
    pub numThreads: i32,
    pub runningTask: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ThreadPool
impl crate::java::lang::JavaCycles::JavaTrace for ThreadPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.lockObject, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NULL_RUNNABLE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.threadPoolStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.threadObjectUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.taskQueue, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.lockObject);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NULL_RUNNABLE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.threadPoolStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.threadObjectUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.taskQueue);
    }
}

pub static ThreadPool_ROOT_NAME: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("-PooledThread-"));
pub static ThreadPool_NORMAL_PRIORITY: crate::JavaStatic<i32> = crate::JavaStatic::new(|| unsafe { crate::java::lang::Thread::Thread_NORM_PRIORITY.clone() }.clone());

impl ThreadPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut poolName: String, mut numThreads: i32, mut priority: i32) -> Self {
        let mut this = Self {
            lockObject: None,
            logUtil: None,
            commonStrings: None,
            NULL_RUNNABLE: None,
            threadPoolStrings: None,
            threadObjectUtil: None,
            poolName: String::new(),
            priority: 0,
            isAlive: false,
            taskQueue: None,
            threadID: 0,
            numThreads: 0,
            runningTask: false,
        };
        this.lockObject = Some(Rc::new(RefCell::new(Box::new(()) as Box<dyn std::any::Any>)));
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.NULL_RUNNABLE = NullRunnable::getInstance();
        this.threadPoolStrings = ThreadPoolStrings::getInstance();
        this.threadObjectUtil = ThreadObjectUtil::getInstance();
        this.isAlive = false;
        this.taskQueue = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance();
        this.poolName = poolName.clone();
        this.priority = priority.clone();
        this.numThreads = numThreads.clone();
        this
    }

    pub fn new(mut poolName: String, mut numThreads: i32, mut priority: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(poolName, numThreads, priority)))))
    }
    

    pub fn init(&mut self) {
        if !self.isAlive {
            self.isAlive = true;
            self.taskQueue = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            let mut pooledThread: Option<Rc<RefCell<PooledThread>>> = None;
            for i in (0..self.numThreads) {
                pooledThread = PooledThread::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
                jcall!(pooledThread).setPriority(self.priority.clone());
                jcall!(pooledThread).start();
            }
        }
    }
    

    // throws Exception
    pub fn runAPriorityTask(&mut self) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn runTaskWithPriority(&mut self, mut task: Option<Rc<RefCell<dyn PriorityRunnable>>>) {
        { // synchronized (self.lockObject)
            if !self.isAlive {
                { let java_arguments = (); crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
            if !crate::java::lang::JavaSelf::java_is_null(&(task)) {
                let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.taskQueue)) };
                let mut runnable: Option<Rc<RefCell<dyn PriorityRunnable>>> = None;
                let mut lowerPriorityRunnable: Option<Rc<RefCell<dyn PriorityRunnable>>> = ({ let java_field = jcall!(self.threadObjectUtil).NULL_PRIORITY_RUNNABLE.clone(); java_field }).clone();
                for index in (0..size) {
                    runnable = { let java_value = ({ let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.taskQueue), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn PriorityRunnable>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                    if ({ let java_value = jcall!(runnable).getPriority(); java_value }) > jcall!(task).getPriority() {
                        lowerPriorityRunnable = runnable.clone();
                        break;
                    }
                }
                if match (&lowerPriorityRunnable, &({ let java_field = jcall!(self.threadObjectUtil).NULL_PRIORITY_RUNNABLE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(task.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.taskQueue), java_arguments.0) };
                } else {
                    let mut index: i32 = jcall!(self.taskQueue).indexOf(crate::java::lang::JavaSelf::java_box_reference(lowerPriorityRunnable.clone()));
                    jcall!(self.taskQueue).addAt(index.clone(), crate::java::lang::JavaSelf::java_box_reference(task.clone()));
                }
                crate::java::lang::ObjectMonitor::notify();
            }
        }
    }
    

    pub fn runTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
        { // synchronized (self.lockObject)
            if !self.isAlive {
                { let java_arguments = (); crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
            if !crate::java::lang::JavaSelf::java_is_null(&(task)) {
                { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(task.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.taskQueue), java_arguments.0) };
                crate::java::lang::ObjectMonitor::notify();
            }
        }
    }
    

    // throws InterruptedException
    pub fn getTask(&mut self) -> Option<Rc<RefCell<dyn Runnable>>> {
        { // synchronized (self.lockObject)
            while ({ let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.taskQueue)) }) == 0 {
                if !self.isAlive {
                    return self.NULL_RUNNABLE.clone().map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>);
                }
                crate::java::lang::ObjectMonitor::wait();
            }
            let mut runnable: Option<Rc<RefCell<dyn Runnable>>> = { let java_object = (jcall!(self.taskQueue).removeAt(0)).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn Runnable>>>>().expect("ClassCastException").clone() }) };
            return runnable.clone();
        }
    }
    

    pub fn clear(&mut self) {
        { // synchronized (self.lockObject)
            if self.isAlive {
                { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.taskQueue)) };
            }
        }
    }
    

    pub fn close(&mut self) {
        { // synchronized (self.lockObject)
            if self.isAlive {
                self.isAlive = false;
                { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.taskQueue)) };
                crate::java::lang::ObjectMonitor::notifyAll();
            }
        }
    }
    

    pub fn join(&mut self) {
        { // synchronized (self.lockObject)
            self.isAlive = false;
            { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.taskQueue)) };
            crate::java::lang::ObjectMonitor::notifyAll();
        }
    }
    

    pub fn isBusy(&mut self) -> bool {
        if !self.isAlive {
            return false;
        }
        if ({ let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.taskQueue)) }) > 0 {
            return true;
        }
        if self.runningTask {
            return true;
        }
        return false;
    }
    

    pub fn threadStarted(&mut self) {
    }
    

    pub fn threadStopped(&mut self) {
        if self.numThreads == 1 {
            self.isAlive = false;
            { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.taskQueue)) };
        }
    }
    

    pub fn startTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
    }
    

    pub fn completedTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
    }
    

    pub fn createName(&mut self) -> String {
        return jcall!(StringMaker::new()).append(self.poolName.clone()).append(ThreadPool_ROOT_NAME.with(Clone::clone).clone()).appendint({ let value = self.threadID; self.threadID += 1; value }).toString();
    }
    

    pub fn initOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ThreadPoolDyn>>>) {
        if !({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().isAlive.clone(); java_field }) {
            jcall!(sharedReceiver).as_ThreadPool_mut().isAlive = true;
            jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            let mut pooledThread: Option<Rc<RefCell<PooledThread>>> = None;
            for i in (0..{ let java_bound = ({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().numThreads.clone(); java_field }); java_bound }) {
                pooledThread = PooledThread::new(sharedReceiver.clone());
                jcall!(pooledThread).setPriority(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().priority.clone(); java_field }).clone());
                jcall!(pooledThread).start();
            }
        }
    }
    

    pub fn runTaskWithPriorityOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ThreadPoolDyn>>>, mut task: Option<Rc<RefCell<dyn PriorityRunnable>>>) {
        { // synchronized (({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().lockObject.clone(); java_field }))
            if !({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().isAlive.clone(); java_field }) {
                { let pool = (sharedReceiver).clone(); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::initOnReference(pool.clone()) } else { let result = jcall!(pool).init(); result } };
            }
            if !crate::java::lang::JavaSelf::java_is_null(&(task)) {
                let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field }))) };
                let mut runnable: Option<Rc<RefCell<dyn PriorityRunnable>>> = None;
                let mut lowerPriorityRunnable: Option<Rc<RefCell<dyn PriorityRunnable>>> = ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().threadObjectUtil.clone(); java_field })).NULL_PRIORITY_RUNNABLE.clone(); java_field }).clone();
                for index in (0..size) {
                    runnable = { let java_value = ({ let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field })), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn PriorityRunnable>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                    if ({ let java_value = jcall!(runnable).getPriority(); java_value }) > jcall!(task).getPriority() {
                        lowerPriorityRunnable = runnable.clone();
                        break;
                    }
                }
                if match (&lowerPriorityRunnable, &({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().threadObjectUtil.clone(); java_field })).NULL_PRIORITY_RUNNABLE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(task.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field })), java_arguments.0) };
                } else {
                    let mut index: i32 = jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field })).indexOf(crate::java::lang::JavaSelf::java_box_reference(lowerPriorityRunnable.clone()));
                    jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field })).addAt(index.clone(), crate::java::lang::JavaSelf::java_box_reference(task.clone()));
                }
                crate::java::lang::ObjectMonitor::notify();
            }
        }
    }
    

    pub fn runTaskOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ThreadPoolDyn>>>, mut task: Option<Rc<RefCell<dyn Runnable>>>) {
        { // synchronized (({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().lockObject.clone(); java_field }))
            if !({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().isAlive.clone(); java_field }) {
                { let pool = (sharedReceiver).clone(); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::initOnReference(pool.clone()) } else { let result = jcall!(pool).init(); result } };
            }
            if !crate::java::lang::JavaSelf::java_is_null(&(task)) {
                { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(task.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field })), java_arguments.0) };
                crate::java::lang::ObjectMonitor::notify();
            }
        }
    }
    

    // throws InterruptedException
    pub fn getTaskOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ThreadPoolDyn>>>) -> Option<Rc<RefCell<dyn Runnable>>> {
        { // synchronized (({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().lockObject.clone(); java_field }))
            while ({ let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field }))) }) == 0 {
                if !({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().isAlive.clone(); java_field }) {
                    return ({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().NULL_RUNNABLE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>);
                }
                crate::java::lang::ObjectMonitor::wait();
            }
            let mut runnable: Option<Rc<RefCell<dyn Runnable>>> = { let java_object = (jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field })).removeAt(0)).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn Runnable>>>>().expect("ClassCastException").clone() }) };
            return runnable.clone();
        }
    }
    

    pub fn joinOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ThreadPoolDyn>>>) {
        { // synchronized (({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().lockObject.clone(); java_field }))
            jcall!(sharedReceiver).as_ThreadPool_mut().isAlive = false;
            { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(({ let java_field = jcall!(sharedReceiver).as_ThreadPool_mut().taskQueue.clone(); java_field }))) };
            crate::java::lang::ObjectMonitor::notifyAll();
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ThreadPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            lockObject: None,
            logUtil: None,
            commonStrings: None,
            NULL_RUNNABLE: None,
            threadPoolStrings: None,
            threadObjectUtil: None,
            poolName: String::new(),
            priority: 0,
            isAlive: false,
            taskQueue: None,
            threadID: 0,
            numThreads: 0,
            runningTask: false,
        }
    }
}
pub trait ThreadPoolDyn: std::any::Any {
    fn as_ThreadPool(&self) -> &ThreadPool;
    fn as_ThreadPool_mut(&mut self) -> &mut ThreadPool;
    fn init(&mut self) { ThreadPool::init(self.as_ThreadPool_mut()) }
    fn runAPriorityTask(&mut self) { ThreadPool::runAPriorityTask(self.as_ThreadPool_mut()) }
    fn runTaskWithPriority(&mut self, mut task: Option<Rc<RefCell<dyn PriorityRunnable>>>) { ThreadPool::runTaskWithPriority(self.as_ThreadPool_mut(), task) }
    fn runTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) { ThreadPool::runTask(self.as_ThreadPool_mut(), task) }
    fn getTask(&mut self) -> Option<Rc<RefCell<dyn Runnable>>> { ThreadPool::getTask(self.as_ThreadPool_mut()) }
    fn clear(&mut self) { ThreadPool::clear(self.as_ThreadPool_mut()) }
    fn close(&mut self) { ThreadPool::close(self.as_ThreadPool_mut()) }
    fn join(&mut self) { ThreadPool::join(self.as_ThreadPool_mut()) }
    fn isBusy(&mut self) -> bool { ThreadPool::isBusy(self.as_ThreadPool_mut()) }
    fn threadStarted(&mut self) { ThreadPool::threadStarted(self.as_ThreadPool_mut()) }
    fn threadStopped(&mut self) { ThreadPool::threadStopped(self.as_ThreadPool_mut()) }
    fn startTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) { ThreadPool::startTask(self.as_ThreadPool_mut(), task) }
    fn completedTask(&mut self, mut task: Option<Rc<RefCell<dyn Runnable>>>) { ThreadPool::completedTask(self.as_ThreadPool_mut(), task) }
    fn createName(&mut self) -> String { ThreadPool::createName(self.as_ThreadPool_mut()) }
}
impl ThreadPoolDyn for ThreadPool {
    fn as_ThreadPool(&self) -> &ThreadPool { self }
    fn as_ThreadPool_mut(&mut self) -> &mut ThreadPool { self }
}


