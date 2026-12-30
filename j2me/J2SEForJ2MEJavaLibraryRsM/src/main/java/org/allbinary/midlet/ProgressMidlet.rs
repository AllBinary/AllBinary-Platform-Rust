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
// package org.allbinary.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::org::allbinary::canvas::Processor::Processor;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactory;
use crate::org::allbinary::thread::PrimaryThreadPool::PrimaryThreadPool;
use crate::org::allbinary::thread::ThreadPool::ThreadPool;
use crate::java::lang::Exception::*;
use super::AllBinaryMidlet::AllBinaryMidlet;
use super::ExitRunnable::ExitRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//J2SEForJ2ME
pub struct ProgressMidlet {
    pub base: AllBinaryMidlet,
    pub abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ProgressMidlet
impl crate::java::lang::JavaCycles::JavaTrace for ProgressMidlet {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.abeClientInformation, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.abeClientInformation);
    }
}


impl ProgressMidlet {
    

    pub fn new_struct(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(clientInformationFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct();
        { let java_arguments = (); crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn::preInit(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        this.abeClientInformation = { let java_value = (jcall!(clientInformationFactory).getInstance()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn AbeClientInformationInterface>>);
    }

    pub fn new(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(clientInformationFactory);
        this
    }
    

    pub fn preInit(&mut self) {
    }
    

    pub fn exitProgress(&mut self, mut isProgress: bool) {
        let mut processor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> = jcall!(MidletExitProcessorFactory::MidletExitProcessorFactory::getInstance()).getExitInstance(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut primaryThreadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>> = PrimaryThreadPool::getInstance();
            let mut runnable: Option<Rc<RefCell<dyn Runnable>>> = ExitRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), processor.clone(), isProgress.clone()).map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>).map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>);
            { let pool = (primaryThreadPool).clone(); let task = runnable.clone(); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::runTaskOnReference(pool.clone(), task) } else { let result = jcall!(pool).runTask(task); result } };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("exit"), crate::java_into_object(e.clone()));
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                jcall!(processor).process();
            })) {
                Ok(_) => {}
                Err(e2) => {
            let e2: String = crate::java::lang::Exception::java_panic_message(&e2);

                jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("exit"), crate::java_into_object(e.clone()));
                }
            }
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: AllBinaryMidlet::default_struct(),
            abeClientInformation: None,
        }
    }
}
impl std::ops::Deref for ProgressMidlet {
    type Target = AllBinaryMidlet;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ProgressMidlet {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait ProgressMidletDyn: crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn {
    fn as_ProgressMidlet(&self) -> &ProgressMidlet;
    fn as_ProgressMidlet_mut(&mut self) -> &mut ProgressMidlet;
    fn preInit(&mut self) { ProgressMidlet::preInit(self.as_ProgressMidlet_mut()) }
    fn exitProgress(&mut self, mut isProgress: bool) { ProgressMidlet::exitProgress(self.as_ProgressMidlet_mut(), isProgress) }
}
impl ProgressMidletDyn for ProgressMidlet {
    fn as_ProgressMidlet(&self) -> &ProgressMidlet { self }
    fn as_ProgressMidlet_mut(&mut self) -> &mut ProgressMidlet { self }
}

impl crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn for ProgressMidlet {
    fn as_AllBinaryMidlet(&self) -> &crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &self.base }
    fn as_AllBinaryMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &mut self.base }
}
impl crate::javax::microedition::midlet::MIDlet::MIDletDyn for ProgressMidlet {
    fn as_MIDlet(&self) -> &crate::javax::microedition::midlet::MIDlet::MIDlet { &self.base.base }
    fn as_MIDlet_mut(&mut self) -> &mut crate::javax::microedition::midlet::MIDlet::MIDlet { &mut self.base.base }
    fn startApp(&mut self) { crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet::startApp(crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::as_AllBinaryMidlet_mut(self)) }
    fn pauseApp(&mut self) { crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet::pauseApp(crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::as_AllBinaryMidlet_mut(self)) }
    fn destroyApp(&mut self, p1: bool) { crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet::destroyApp(crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::as_AllBinaryMidlet_mut(self), p1) }
}
impl crate::javax::microedition::lcdui::CommandListener::CommandListener for ProgressMidlet {
    fn commandAction(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, p2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet::commandAction(crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::as_AllBinaryMidlet_mut(self), p1, p2) }
}


