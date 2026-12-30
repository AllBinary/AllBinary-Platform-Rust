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
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas;
use crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas;
use crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvas;
use crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface;
use crate::org::allbinary::game::displayable::canvas::RunnableCanvasSingleThreadStartRunnable::RunnableCanvasSingleThreadStartRunnable;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Thread::*;
use super::ABRunnable::ABRunnable;
use super::ThreadPool::ThreadPool;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ThreadFactoryUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ThreadFactoryUtil
impl crate::java::lang::JavaCycles::JavaTrace for ThreadFactoryUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static ThreadFactoryUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ThreadFactoryUtil>>>> = crate::JavaStatic::new(|| ThreadFactoryUtil::new());

impl ThreadFactoryUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ThreadFactoryUtil>>> {
        return ThreadFactoryUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn getInstanceGameCanvasRunnable(&mut self, mut runnable: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>>) -> Option<Rc<RefCell<Thread>>> {
        return { let java_arguments = (runnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>), jcall!(runnable).getType(),); self.getInstanceType(java_arguments.0, java_arguments.1) };
    }
    

    pub fn getInstanceForRunnable(&mut self, mut runnable: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>>) -> Option<Rc<RefCell<Thread>>> {
        return { let java_arguments = (runnable.clone().map(|_java_reference| -> Rc<RefCell<dyn Runnable>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }), jcall!(runnable).getType(),); self.getInstanceType(java_arguments.0, java_arguments.1) };
    }
    

    pub fn getInstanceType(&mut self, mut runnable: Option<Rc<RefCell<dyn Runnable>>>, mut r#type: i32) -> Option<Rc<RefCell<Thread>>> {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        if J2MEUtil::isHTML() {
            if r#type == crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvas_TYPE.with(Clone::clone) || r#type == crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas_TYPE.with(Clone::clone) {
                let mut demoGameSingleThreadStartRunnable: Option<Rc<RefCell<RunnableCanvasSingleThreadStartRunnable>>> = RunnableCanvasSingleThreadStartRunnable::new((runnable).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
                PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(String::from("Using Pseudo Thread for DemoCanvas/AllBinaryGameCanvas under PlayN/HTML5: ")).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(runnable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
                let mut primaryThreadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>> = PrimaryThreadPool::PrimaryThreadPool::getInstance();
                { let pool = (primaryThreadPool).clone(); let task = demoGameSingleThreadStartRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::runTaskOnReference(pool.clone(), task) } else { let result = jcall!(pool).runTask(task); result } };
            } else {
                PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(String::from("Using Pseudo Thread for Runnable under PlayN/HTML5: ")).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(runnable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
                let mut primaryThreadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>> = PrimaryThreadPool::PrimaryThreadPool::getInstance();
                { let pool = (primaryThreadPool).clone(); let task = runnable.clone(); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::runTaskOnReference(pool.clone(), task) } else { let result = jcall!(pool).runTask(task); result } };
            }
        }
        let mut thread: Option<Rc<RefCell<Thread>>> = Thread::new2(crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvas::thread_target(runnable.clone()), { let java_argument = String::from("Runnable"); java_argument });
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(thread).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return thread.clone();
    }
    

    pub fn start(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) {
        jcall!(thread).start();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ThreadFactoryUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
        }
    }
}

