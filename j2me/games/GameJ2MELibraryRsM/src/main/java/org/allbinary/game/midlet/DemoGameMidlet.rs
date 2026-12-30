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
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactory;
use crate::org::allbinary::thread::PrimaryThreadPool::PrimaryThreadPool;
use crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;
use super::GameMidlet::GameMidlet;
use super::DemoRunnable::DemoRunnable;
use super::CreateGameRunnable::CreateGameRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DemoGameMidlet {
    pub base: GameMidlet,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DemoGameMidlet
impl crate::java::lang::JavaCycles::JavaTrace for DemoGameMidlet {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl DemoGameMidlet {
    

    pub fn new_struct(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(clientInformationFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(clientInformationFactory.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(clientInformationFactory);
        this
    }
    

    // throws Exception
    pub fn isContinue(&mut self) -> bool {
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = { let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getStartStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        if !crate::java::lang::JavaSelf::java_is_null(&(hashtable)) && jcall!(hashtable).size() > 0 {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn getHighestLevel(&mut self) -> i32 {
        return 1;
    }
    

    // throws Exception
    pub fn createDemoGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CREATE.clone(); java_field }).clone());
        return crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn GameCanvasRunnableInterface>>);
    }
    

    // throws Exception
    pub fn createGameCanvasRunnable(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn createGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        return { let java_arguments = ({ let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) },); crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn::createGameCanvasRunnable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn demoSetup(&mut self) {
    }
    

    pub fn postDemoSetup(&mut self) {
    }
    

    // throws Exception
    // synchronized
    pub fn setDemo(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setDemo"));
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        jcall!(progressCanvas).start();
        { let pool = (PrimaryThreadPool::getInstance()).clone(); let task = DemoRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::runTaskOnReference(pool.clone(), task) } else { let result = jcall!(pool).runTask(task); result } };
    }
    

    // throws Exception
    // synchronized
    pub fn createGame(&mut self) {
        let mut CREATE_GAME: String = String::from("createGame");
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), CREATE_GAME.clone());
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        jcall!(progressCanvas).start();
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = { let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getStartStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (({ let java_field = jcall!(StdUtil::getInstance()).NULL_TABLE.clone(); java_field }).clone(),); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setStartStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let pool = (PrimaryThreadPool::getInstance()).clone(); let task = CreateGameRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), hashtable.clone()).map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::runTaskOnReference(pool.clone(), task) } else { let result = jcall!(pool).runTask(task); result } };
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).END.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), CREATE_GAME.clone());
    }
    

    pub fn isReady(&mut self) -> bool {
        return true;
    }
    

    // throws Exception
    pub fn createDemoGameCanvasRunnableInterfaceOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoGameMidletDyn>>>) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoGameMidlet_mut().logUtil.clone(); java_field })).putF(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoGameMidlet_mut().commonStrings.clone(); java_field })).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoGameMidlet_mut().commonStrings.clone(); java_field })).CREATE.clone(); java_field }).clone());
        return crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn GameCanvasRunnableInterface>>);
    }
    

    // throws Exception
    pub fn createGameCanvasRunnableOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoGameMidletDyn>>>, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoGameMidlet_mut().commonStrings.clone(); java_field })).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn createGameCanvasRunnableInterfaceOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoGameMidletDyn>>>) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        return { let receiver = (sharedReceiver).clone(); let manager = jcall!(sharedReceiver).createGameLayerManager(); let reference = receiver.as_ref().expect("null canvas factory"); let function = reference.borrow().createGameCanvasRunnableOnReferenceFn(); function(reference.as_ref().as_ptr() as *mut () as usize, manager) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GameMidlet::default_struct(),
        }
    }
}
impl std::ops::Deref for DemoGameMidlet {
    type Target = GameMidlet;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DemoGameMidlet {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait DemoGameMidletDyn: crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn {
    fn as_DemoGameMidlet(&self) -> &DemoGameMidlet;
    fn as_DemoGameMidlet_mut(&mut self) -> &mut DemoGameMidlet;
    fn isContinue(&mut self) -> bool { DemoGameMidlet::isContinue(self.as_DemoGameMidlet_mut()) }
    fn getHighestLevel(&mut self) -> i32 { DemoGameMidlet::getHighestLevel(self.as_DemoGameMidlet_mut()) }
    fn createDemoGameCanvasRunnableInterfaceOnReferenceFn(&self) -> fn(address: usize) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface>>> { |address| crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet::createDemoGameCanvasRunnableInterfaceOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(address)) }
    fn createDemoGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> { DemoGameMidlet::createDemoGameCanvasRunnableInterface(self.as_DemoGameMidlet_mut()) }
    fn createGameCanvasRunnableOnReferenceFn(&self) -> fn(address: usize, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface>>> { |address, p1| crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet::createGameCanvasRunnableOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(address), p1) }
    fn createGameCanvasRunnable(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> { DemoGameMidlet::createGameCanvasRunnable(self.as_DemoGameMidlet_mut(), allBinaryGameLayerManager) }
    fn createGameCanvasRunnableInterfaceOnReferenceFn(&self) -> fn(address: usize) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface>>> { |address| crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet::createGameCanvasRunnableInterfaceOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(address)) }
    fn createGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> { DemoGameMidlet::createGameCanvasRunnableInterface(self.as_DemoGameMidlet_mut()) }
    fn demoSetup(&mut self) { DemoGameMidlet::demoSetup(self.as_DemoGameMidlet_mut()) }
    fn postDemoSetup(&mut self) { DemoGameMidlet::postDemoSetup(self.as_DemoGameMidlet_mut()) }
    fn isReady(&mut self) -> bool { DemoGameMidlet::isReady(self.as_DemoGameMidlet_mut()) }
}
impl DemoGameMidletDyn for DemoGameMidlet {
    fn as_DemoGameMidlet(&self) -> &DemoGameMidlet { self }
    fn as_DemoGameMidlet_mut(&mut self) -> &mut DemoGameMidlet { self }
}

impl crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn for DemoGameMidlet {
    fn as_GameMidlet(&self) -> &crate::org::allbinary::game::midlet::GameMidlet::GameMidlet { &self.base }
    fn as_GameMidlet_mut(&mut self) -> &mut crate::org::allbinary::game::midlet::GameMidlet::GameMidlet { &mut self.base }
    fn setDemo(&mut self) { Self::setDemo(self) }
    fn createGame(&mut self) { Self::createGame(self) }
}
impl crate::javax::microedition::midlet::MIDlet::MIDletDyn for DemoGameMidlet {
    fn as_MIDlet(&self) -> &crate::javax::microedition::midlet::MIDlet::MIDlet { &self.base.base.base.base }
    fn as_MIDlet_mut(&mut self) -> &mut crate::javax::microedition::midlet::MIDlet::MIDlet { &mut self.base.base.base.base }
    fn startApp(&mut self) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::startApp(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
    fn pauseApp(&mut self) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::pauseApp(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
    fn destroyApp(&mut self, p1: bool) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::destroyApp(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1) }
    fn isResized(&mut self) -> bool { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::isResized(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
    fn setResized(&mut self, p1: bool) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::setResized(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1) }
}
impl crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn for DemoGameMidlet {
    fn as_AllBinaryMidlet(&self) -> &crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &self.base.base.base }
    fn as_AllBinaryMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &mut self.base.base.base }
    fn destroyAppInRunnable(&mut self, p1: bool, p2: bool) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::destroyAppInRunnable(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1, p2) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::util::ABHashtable::ABHashtable<crate::JavaObject, crate::JavaObject>>>> { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::getCurrentStateHashtable(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
}
impl crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn for DemoGameMidlet {
    fn as_ProgressMidlet(&self) -> &crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet { &self.base.base }
    fn as_ProgressMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet { &mut self.base.base }
}
impl crate::javax::microedition::lcdui::CommandListener::CommandListener for DemoGameMidlet {
    fn commandAction(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, p2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::commandAction(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1, p2) }
}


