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
// package org.allbinary.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::game::displayable::canvas::NullWaitGameRunnable::NullWaitGameRunnable;
use crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas;
use crate::org::allbinary::logic::ABSystemWrapper::ABSystemWrapper;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::thread::NullThread::NullThread;
use crate::org::allbinary::thread::RunnableInterface::RunnableInterface;
use crate::org::allbinary::thread::ThreadObjectUtil::ThreadObjectUtil;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::Processor::Processor;
use super::RunnableCanvasRefreshHelper::RunnableCanvasRefreshHelper;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RunnableCanvas {
    pub base: MyCanvas,
    pub nullUtil: Option<Rc<RefCell<NullUtil>>>,
    pub stdUtil: Option<Rc<RefCell<StdUtil>>>,
    pub systemWrapper: Option<Rc<RefCell<ABSystemWrapper>>>,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub thread: Option<Rc<RefCell<Thread>>>,
    pub currentThread: Option<Rc<RefCell<Thread>>>,
    pub running: bool,
    pub loopTimeHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub runnableCanvasRefreshHelper: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub commonLabels: Option<Rc<RefCell<CommonLabels>>>,
    pub threadObjectUtil: Option<Rc<RefCell<ThreadObjectUtil>>>,
    pub SET_RUNNING: String,
    pub IS_RUNNING: String,
    pub THREAD: String,
    pub NOT_EQUAL: String,
    pub PAUSE_SLEEP: String,
    pub START_PAUSE: String,
    pub END_PAUSE: String,
    pub PROCESS_LOOP_SLEEP: String,
    pub pauseWait: i64,
    pub notified: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RunnableCanvas
impl crate::java::lang::JavaCycles::JavaTrace for RunnableCanvas {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.nullUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.stdUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.systemWrapper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.thread, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.currentThread, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.loopTimeHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.runnableCanvasRefreshHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonLabels, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.threadObjectUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.nullUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.stdUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.systemWrapper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.thread);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.currentThread);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.loopTimeHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.runnableCanvasRefreshHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonLabels);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.threadObjectUtil);
    }
}

impl RunnableInterface for RunnableCanvas {
    fn isRunning(&mut self) -> bool { Self::isRunning(self) }
    fn setRunning(&mut self, mut running: bool) { Self::setRunning(self, running) }
    fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) { Self::setThread(self, thread) }
}
impl crate::Runnable for RunnableCanvas {
    fn run(&mut self) { Self::run(self) }
}

impl RunnableCanvas {
    

    pub fn new_struct(mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut childNameList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut hasParam: bool) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(commandListener, childNameList, hasParam);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut childNameList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut hasParam: bool) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = ({ let java_field = jcall!(CommonStrings::getInstance()).UNKNOWN.clone(); java_field }).clone(); java_argument }, childNameList.clone());
        this.nullUtil = NullUtil::getInstance();
        this.stdUtil = StdUtil::getInstance();
        this.systemWrapper = ABSystemWrapper::getInstance();
        this.tsUtil = TsUtil::getInstance();
        this.thread = crate::org::allbinary::thread::NullThread::NullThread_NULL_THREAD.with(Clone::clone).clone();
        this.currentThread = crate::org::allbinary::thread::NullThread::NullThread_NULL_THREAD.with(Clone::clone).clone();
        this.loopTimeHelper = TimeDelayHelper::new({ let java_argument = ({ let java_field = jcall!(NullWaitGameRunnable::getInstance()).as_GameRunnable_mut().WAIT.clone(); java_field }).clone(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.runnableCanvasRefreshHelper = Processor::getInstance();
        this.commonLabels = CommonLabels::getInstance();
        this.threadObjectUtil = ThreadObjectUtil::getInstance();
        this.SET_RUNNING = String::from("setRunning");
        this.IS_RUNNING = String::from("isRunning");
        this.THREAD = String::from("Thread: ");
        this.NOT_EQUAL = String::from(" != ");
        this.PAUSE_SLEEP = String::from("pause sleep");
        this.START_PAUSE = String::from("start pause - game thread sleep at: ");
        this.END_PAUSE = String::from("end pause - game thread sleep at: ");
        this.PROCESS_LOOP_SLEEP = String::from("processLoopSleep");
        this.pauseWait = 0_i64;
        this.notified = false;
        // super(...) is in the struct literal above
        { let java_receiver = this.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("RunnableCanvas delay: ")).appendint(({ let java_field = jcall!(this.loopTimeHelper).as_TimeDelayHelper_mut().delay.clone(); java_field }).clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        this.runnableCanvasRefreshHelper = RunnableCanvasRefreshHelper::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>);
        if !crate::java::lang::JavaSelf::java_is_null(&(commandListener)) {
            { let java_arguments = (commandListener.clone(),); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::initCommands(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        } else if hasParam {
            jcall!(this.logUtil).putF(String::from("commandListener was null"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initCommands"));
        }
    }

    pub fn new(mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut childNameList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut hasParam: bool) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(commandListener, childNameList, hasParam);
        this
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initCommands"));
    }
    

    pub fn isMainCanvas(&mut self) -> bool {
        if !crate::java::lang::JavaSelf::java_is_null(&({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })) {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) {
        self.thread = thread.clone();
    }
    

    pub fn setRunning(&mut self, mut running: bool) {
        self.running = running.clone();
        if !self.running {
            self.thread = { let java_value = (crate::org::allbinary::thread::NullThread::NullThread_NULL_THREAD.with(Clone::clone)).clone(); java_value }.clone();
            { // synchronized (self)
                { let receiver = (self.threadObjectUtil).clone(); let args = (crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))),); receiver.as_ref().expect("null thread utility"); crate::java::lang::ObjectMonitor::notify() };
            }
        }
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(self.IS_RUNNING.clone()).appendboolean(self.running.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.SET_RUNNING.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    // synchronized
    pub fn isRunning(&mut self) -> bool {
        if match (&self.thread, &self.currentThread) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return self.running.clone();
        } else {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(self.THREAD.clone());
            if !crate::java::lang::JavaSelf::java_is_null(&(self.thread)) {
                { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(self.thread).toString(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            }
            jcall!(stringBuffer).append(self.NOT_EQUAL.clone());
            if !crate::java::lang::JavaSelf::java_is_null(&(self.currentThread)) {
                { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(self.currentThread.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            }
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.IS_RUNNING.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            return false;
        }
    }
    

    pub fn getLoopTimeHelperP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>> {
        return self.loopTimeHelper.clone();
    }
    

    pub fn setWait(&mut self, mut wait: i32) {
        jcall!(self.loopTimeHelper).as_TimeDelayHelper_mut().delay = wait.clone();
        self.pauseWait = ((wait) as i64) * 3_i64;
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("setWait - delay: ")).appendint(({ let java_field = jcall!(self.loopTimeHelper).as_TimeDelayHelper_mut().delay.clone(); java_field }).clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn getWait(&mut self) -> i32 {
        return ({ let java_field = jcall!(self.loopTimeHelper).as_TimeDelayHelper_mut().delay.clone(); java_field }).clone();
    }
    

    pub fn setCurrentThread(&mut self) {
        self.currentThread = { let java_value = (Thread::currentThread()).clone(); java_value };
    }
    

    pub fn setCurrentThreadFake(&mut self) {
        self.currentThread = self.thread.clone();
    }
    

    pub fn showNotify(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::stopWaiting(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("showNotify"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn stopWaiting(&mut self) {
        self.notified = true;
        { // synchronized (self)
            { let receiver = (self.threadObjectUtil).clone(); let args = (crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))),); receiver.as_ref().expect("null thread utility"); crate::java::lang::ObjectMonitor::notify() };
        }
        { let java_arguments = (); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::repaint(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    // throws Exception
    // synchronized
    pub fn waitOnNotify(&mut self, mut wait: i64) {
        if !self.notified {
            if wait > 0_i64 {
                { let receiver = (self.threadObjectUtil).clone(); let args = (crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))), wait,); receiver.as_ref().expect("null thread utility"); crate::java::lang::JavaLock::waitUnlocked(args.1 as i64) };
            } else {
                { let receiver = (self.threadObjectUtil).clone(); let args = (crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))),); receiver.as_ref().expect("null thread utility"); crate::java::lang::ObjectMonitor::wait() };
            }
        }
    }
    

    // throws Exception
    pub fn processSleep(&mut self) {
        crate::java::lang::Thread::Thread::sleep((self.pauseWait.clone()) as i64);
    }
    

    pub fn isPausable(&mut self) -> bool {
        return false;
    }
    

    // throws Exception
    pub fn processGameSleep(&mut self, mut sleep: i64) {
        crate::java::lang::Thread::Thread::sleep((sleep.clone()) as i64);
    }
    

    // throws Exception
    pub fn processLoopSleep(&mut self) {
        { let helper = self.runnableCanvasRefreshHelper.clone(); if std::any::Any::type_id(&*jcall!(helper)) == std::any::TypeId::of::<crate::org::allbinary::canvas::RunnableCanvasRefreshHelper::RunnableCanvasRefreshHelper>() { self.repaint(); } else { jcall!(helper).process(); } };
        if { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::isPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            if ({ let java_value = { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) && !{ let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isSingleThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                let mut currentTimeMillis: i64 = jcall!(self.systemWrapper).currentTimeMillis();
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(self.START_PAUSE.clone()).appendlong(currentTimeMillis.clone()).append(self.PAUSE_SLEEP.clone()).appendlong(self.pauseWait.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_LOOP_SLEEP.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                while ({ let java_value = ({ let java_value = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::isPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) && { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) && !{ let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isSingleThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                    { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::processSleep(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                    if !{ let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isPausable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                        { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(self.END_PAUSE.clone()).appendlong(currentTimeMillis.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_LOOP_SLEEP.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                        return;
                    }
                }
            }
        }
        let mut elapsedTime: i64 = jcall!(self.loopTimeHelper).getElapsedTNT();
        let mut wait: i64 = ((({ let java_field = jcall!(self.loopTimeHelper).as_TimeDelayHelper_mut().delay.clone(); java_field })) as i64);
        if elapsedTime > wait {
            elapsedTime = wait.clone();
        } else {
            { let java_arguments = (wait - elapsedTime,); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::processGameSleep(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn isSingleThread(&mut self) -> bool {
        return false;
    }
    

    pub fn run(&mut self) {
        { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setCurrentThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    // throws Exception
    pub fn end2(&mut self) {
    }
    

    pub fn getType(&mut self) -> i32 {
        return -1;
    }
    

    // throws Exception
    pub fn processSleepOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn RunnableCanvasDyn>>>) {
        crate::java::lang::Thread::Thread::sleep((({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().pauseWait.clone(); java_field }).clone()) as i64);
    }
    

    // throws Exception
    pub fn processGameSleepOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn RunnableCanvasDyn>>>, mut sleep: i64) {
        crate::java::lang::Thread::Thread::sleep((sleep.clone()) as i64);
    }
    

    // throws Exception
    pub fn processLoopSleepOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn RunnableCanvasDyn>>>) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().runnableCanvasRefreshHelper.clone(); java_field })).process();
        if jcall!(sharedReceiver).isPaused() {
            let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            if ({ let java_value = jcall!(sharedReceiver).isRunning(); java_value }) && !jcall!(sharedReceiver).isSingleThread() {
                { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                let mut currentTimeMillis: i64 = jcall!(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().systemWrapper.clone(); java_field })).currentTimeMillis();
                { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().logUtil.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().START_PAUSE.clone(); java_field }).clone()).appendlong(currentTimeMillis.clone()).append(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().PAUSE_SLEEP.clone(); java_field }).clone()).appendlong(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().pauseWait.clone(); java_field }).clone()).toString(); java_argument }, crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().PROCESS_LOOP_SLEEP.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                while ({ let java_value = ({ let java_value = jcall!(sharedReceiver).isPaused(); java_value }) && jcall!(sharedReceiver).isRunning(); java_value }) && !jcall!(sharedReceiver).isSingleThread() {
                    Self::processSleepOnReference(sharedReceiver.clone());
                    if !jcall!(sharedReceiver).isPausable() {
                        { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                        { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().logUtil.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().END_PAUSE.clone(); java_field }).clone()).appendlong(currentTimeMillis.clone()).toString(); java_argument }, crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().PROCESS_LOOP_SLEEP.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                        return;
                    }
                }
            }
        }
        let mut elapsedTime: i64 = jcall!(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().loopTimeHelper.clone(); java_field })).getElapsedTNT();
        let mut wait: i64 = ((({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_RunnableCanvas_mut().loopTimeHelper.clone(); java_field })).as_TimeDelayHelper_mut().delay.clone(); java_field })) as i64);
        if elapsedTime > wait {
            elapsedTime = wait.clone();
        } else {
            Self::processGameSleepOnReference(sharedReceiver.clone(), wait - elapsedTime);
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: MyCanvas::default_struct(),
            nullUtil: None,
            stdUtil: None,
            systemWrapper: None,
            tsUtil: None,
            thread: None,
            currentThread: None,
            running: false,
            loopTimeHelper: None,
            runnableCanvasRefreshHelper: None,
            commonLabels: None,
            threadObjectUtil: None,
            SET_RUNNING: String::new(),
            IS_RUNNING: String::new(),
            THREAD: String::new(),
            NOT_EQUAL: String::new(),
            PAUSE_SLEEP: String::new(),
            START_PAUSE: String::new(),
            END_PAUSE: String::new(),
            PROCESS_LOOP_SLEEP: String::new(),
            pauseWait: 0_i64,
            notified: false,
        }
    }
}
impl std::ops::Deref for RunnableCanvas {
    type Target = MyCanvas;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RunnableCanvas {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait RunnableCanvasDyn: crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn {
    fn as_RunnableCanvas(&self) -> &RunnableCanvas;
    fn as_RunnableCanvas_mut(&mut self) -> &mut RunnableCanvas;
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { RunnableCanvas::initCommands(self.as_RunnableCanvas_mut(), cmdListener) }
    fn isMainCanvas(&mut self) -> bool { RunnableCanvas::isMainCanvas(self.as_RunnableCanvas_mut()) }
    fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) { RunnableCanvas::setThread(self.as_RunnableCanvas_mut(), thread) }
    fn setRunning(&mut self, mut running: bool) { RunnableCanvas::setRunning(self.as_RunnableCanvas_mut(), running) }
    fn isRunning(&mut self) -> bool { RunnableCanvas::isRunning(self.as_RunnableCanvas_mut()) }
    fn getLoopTimeHelperP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>> { RunnableCanvas::getLoopTimeHelperP(self.as_RunnableCanvas_mut()) }
    fn setWait(&mut self, mut wait: i32) { RunnableCanvas::setWait(self.as_RunnableCanvas_mut(), wait) }
    fn getWait(&mut self) -> i32 { RunnableCanvas::getWait(self.as_RunnableCanvas_mut()) }
    fn setCurrentThread(&mut self) { RunnableCanvas::setCurrentThread(self.as_RunnableCanvas_mut()) }
    fn setCurrentThreadFake(&mut self) { RunnableCanvas::setCurrentThreadFake(self.as_RunnableCanvas_mut()) }
    fn stopWaiting(&mut self) { RunnableCanvas::stopWaiting(self.as_RunnableCanvas_mut()) }
    fn waitOnNotify(&mut self, mut wait: i64) { RunnableCanvas::waitOnNotify(self.as_RunnableCanvas_mut(), wait) }
    fn processSleep(&mut self) { RunnableCanvas::processSleep(self.as_RunnableCanvas_mut()) }
    fn isPausable(&mut self) -> bool { RunnableCanvas::isPausable(self.as_RunnableCanvas_mut()) }
    fn processGameSleep(&mut self, mut sleep: i64) { RunnableCanvas::processGameSleep(self.as_RunnableCanvas_mut(), sleep) }
    fn processLoopSleep(&mut self) { RunnableCanvas::processLoopSleep(self.as_RunnableCanvas_mut()) }
    fn isSingleThread(&mut self) -> bool { RunnableCanvas::isSingleThread(self.as_RunnableCanvas_mut()) }
    fn run(&mut self) { RunnableCanvas::run(self.as_RunnableCanvas_mut()) }
    fn end2(&mut self) { RunnableCanvas::end2(self.as_RunnableCanvas_mut()) }
    fn getType(&mut self) -> i32 { RunnableCanvas::getType(self.as_RunnableCanvas_mut()) }
}
impl RunnableCanvasDyn for RunnableCanvas {
    fn as_RunnableCanvas(&self) -> &RunnableCanvas { self }
    fn as_RunnableCanvas_mut(&mut self) -> &mut RunnableCanvas { self }
}

impl crate::javax::microedition::lcdui::Canvas::CanvasDyn for RunnableCanvas {
    fn as_Canvas(&self) -> &crate::javax::microedition::lcdui::Canvas::Canvas { &self.base.base }
    fn as_Canvas_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Canvas::Canvas { &mut self.base.base }
}
impl crate::javax::microedition::lcdui::Displayable::DisplayableDyn for RunnableCanvas {
    fn as_Displayable(&self) -> &crate::javax::microedition::lcdui::Displayable::Displayable { &self.base.base.base }
    fn as_Displayable_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Displayable::Displayable { &mut self.base.base.base }
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn hideNotify(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::hideNotify(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn keyPressed(&mut self, p1: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::keyPressed(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1) }
    fn keyRepeated(&mut self, p1: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::keyRepeated(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1) }
    fn keyReleased(&mut self, p1: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::keyReleased(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1) }
    fn pointerPressed(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerPressed(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn pointerReleased(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerReleased(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn pointerDragged(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerDragged(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::paint(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn repaint(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn repaint4(&mut self, p1: i32, p2: i32, p3: i32, p4: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint4(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1, p2, p3, p4) }
    fn sizeChanged2(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::sizeChanged2(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn showNotify(&mut self) { Self::showNotify(self) }
    fn setFullScreenMode(&mut self, p1: bool) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setFullScreenMode(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getTypeAsInt(&mut self) -> i32 { crate::javax::microedition::lcdui::Canvas::Canvas::getTypeAsInt(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
}
impl crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn for RunnableCanvas {
    fn as_MyCanvas(&self) -> &crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &self.base }
    fn as_MyCanvas_mut(&mut self) -> &mut crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &mut self.base }
}
impl crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface for RunnableCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface for RunnableCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeAllCommands(&mut self) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeAllCommands(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
}


