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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Item::Item;
use crate::org::allbinary::game::state::GameState::GameState;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::GameCanvasRunnableInterface::GameCanvasRunnableInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullGameCanvasRunnable {
    pub gameStateFactory: Option<Rc<RefCell<GameStateFactory>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullGameCanvasRunnable
impl crate::java::lang::JavaCycles::JavaTrace for NullGameCanvasRunnable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStateFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStateFactory);
    }
}

pub static NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE: crate::JavaStatic<Option<Rc<RefCell<NullGameCanvasRunnable>>>> = crate::JavaStatic::new(|| NullGameCanvasRunnable::new());
impl GameCanvasRunnableInterface for NullGameCanvasRunnable {
    fn getTitle(&mut self) -> String { Self::getTitle(self) }
    fn isInitialized(&mut self) -> bool { Self::isInitialized(self) }
    fn isPaused(&mut self) -> bool { Self::isPaused(self) }
    fn unPause(&mut self) { Self::unPause(self) }
    fn pause(&mut self) { Self::pause(self) }
    fn isHighScoreSubmitted(&mut self) -> bool { Self::isHighScoreSubmitted(self) }
    fn setHighScoreSubmitted(&mut self, mut highScoreSubmitted: bool) { Self::setHighScoreSubmitted(self, highScoreSubmitted) }
    fn processGameOver(&mut self) { Self::processGameOver(self) }
    fn isGameOver(&mut self) -> bool { Self::isGameOver(self) }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getCurrentStateHashtable(self) }
    fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getLoadStateHashtable(self) }
    fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { Self::setLoadStateHashtable(self, hashtable) }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}
impl crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener for NullGameCanvasRunnable {
    fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) { Self::itemStateChanged(self, item) }
}
impl crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface for NullGameCanvasRunnable {
    fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) { Self::setGameState(self, gameState) }
    fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> { Self::getGameState(self) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for NullGameCanvasRunnable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl crate::org::allbinary::thread::RunnableInterface::RunnableInterface for NullGameCanvasRunnable {
    fn isRunning(&mut self) -> bool { Self::isRunning(self) }
    fn setRunning(&mut self, mut isRunning: bool) { Self::setRunning(self, isRunning) }
    fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) { Self::setThread(self, thread) }
}
impl crate::Runnable for NullGameCanvasRunnable {
    fn run(&mut self) { Self::run(self) }
}

impl NullGameCanvasRunnable {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            gameStateFactory: None,
        };
        this.gameStateFactory = GameStateFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getTitle(&mut self) -> String {
        return ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
    }
    

    pub fn isInitialized(&mut self) -> bool {
        return false;
    }
    

    pub fn isPaused(&mut self) -> bool {
        return false;
    }
    

    pub fn unPause(&mut self) {
    }
    

    pub fn pause(&mut self) {
    }
    

    pub fn isHighScoreSubmitted(&mut self) -> bool {
        return false;
    }
    

    // throws Exception
    pub fn setHighScoreSubmitted(&mut self, mut highScoreSubmitted: bool) {
    }
    

    // throws Exception
    pub fn processGameOver(&mut self) {
    }
    

    pub fn isGameOver(&mut self) -> bool {
        return false;
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
    }
    

    // throws Exception
    pub fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return ({ let java_field = jcall!(StdUtil::getInstance()).NULL_TABLE.clone(); java_field }).clone();
    }
    

    // throws Exception
    pub fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return ({ let java_field = jcall!(StdUtil::getInstance()).NULL_TABLE.clone(); java_field }).clone();
    }
    

    // throws Exception
    pub fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) {
    }
    

    pub fn getType(&mut self) -> i32 {
        return -1;
    }
    

    // throws Exception
    pub fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) {
    }
    

    pub fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> {
        return ({ let java_field = jcall!(self.gameStateFactory).NO_GAME_STATE.clone(); java_field }).clone();
    }
    

    pub fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) {
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn isRunning(&mut self) -> bool {
        return false;
    }
    

    pub fn setRunning(&mut self, mut isRunning: bool) {
    }
    

    // throws Exception
    pub fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) {
    }
    

    pub fn run(&mut self) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameCanvasRunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameCanvasRunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NullGameCanvasRunnable ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            gameStateFactory: None,
        }
    }
}

