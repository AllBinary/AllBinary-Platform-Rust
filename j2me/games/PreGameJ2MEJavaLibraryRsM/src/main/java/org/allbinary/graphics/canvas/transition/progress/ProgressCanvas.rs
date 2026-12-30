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
// package org.allbinary.graphics.canvas.transition.progress
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::NullCanvas::NullCanvas;
use crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener;
use crate::org::allbinary::canvas::Processor::Processor;
use crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas;
use crate::org::allbinary::game::commands::GameCommandsFactory::GameCommandsFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::graphics::form::item::ABCustomGaugeItem::ABCustomGaugeItem;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet;
use crate::org::allbinary::thread::PathFindingThreadPool::PathFindingThreadPool;
use crate::org::allbinary::thread::ThreadPool::ThreadPool;
use crate::java::lang::Exception::*;
use super::ProgressPaintable::ProgressPaintable;
use super::ProgressEndListener::ProgressEndListener;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ProgressCanvas {
    pub base: RunnableCanvas,
    pub hasPainted: bool,
    pub backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>,
    pub GAUGE_PAINTABLE: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub maxValue: f32,
    pub gauge: Option<Rc<RefCell<ABCustomGaugeItem>>>,
    pub TEXT: String,
    pub updateMyFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub allbinaryMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>>,
    pub value: f32,
    pub text: String,
    pub background: bool,
    pub paintable: Option<Rc<RefCell<dyn PaintableInterface>>>,
    pub inProgress: bool,
    pub IN_GAME_PROCESSOR: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub inGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub progressEndListener: Option<Rc<RefCell<ProgressEndListener>>>,
    pub backgroundLabel: String,
    pub START_BACKGROUND: String,
    pub ADD_PORTION: String,
    pub ADD_EARLY_PORTION: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ProgressCanvas
impl crate::java::lang::JavaCycles::JavaTrace for ProgressCanvas {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.backgroundBasicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.GAUGE_PAINTABLE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gauge, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.updateMyFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allbinaryMidlet, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.paintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IN_GAME_PROCESSOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inGameProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.progressEndListener, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.backgroundBasicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.GAUGE_PAINTABLE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gauge);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.updateMyFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allbinaryMidlet);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.paintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IN_GAME_PROCESSOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inGameProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.progressEndListener);
    }
}

impl PaintableInterface for ProgressCanvas {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl UpdateMyFontInterface for ProgressCanvas {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}
impl crate::org::allbinary::thread::RunnableInterface::RunnableInterface for ProgressCanvas {
    fn isRunning(&mut self) -> bool { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::isRunning(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self)) }
    fn setRunning(&mut self, p1: bool) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::setRunning(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self), p1) }
    fn setThread(&mut self, p1: Option<Rc<RefCell<crate::java::lang::Thread::Thread>>>) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::setThread(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self), p1) }
}
impl crate::Runnable for ProgressCanvas {
    fn run(&mut self) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::run(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self)) }
}

impl ProgressCanvas {
    

    pub fn new_struct(mut title: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(title, backgroundBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut title: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn CommandListener>>), { let java_argument = ({ let java_field = jcall!(CanvasStrings::getInstance()).EMPTY_CHILD_NAME_LIST.clone(); java_field }).clone(); java_argument }, false);
        this.GAUGE_PAINTABLE = ProgressPaintable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>);
        this.maxValue = 100.0_f32;
        this.TEXT = ({ let java_field = jcall!(this.commonStrings).LOADING.clone(); java_field }).clone();
        this.updateMyFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.myFontProcessor = this.updateMyFontProcessor.clone();
        this.allbinaryMidlet = AllBinaryMidlet::getNullInstance();
        this.text = this.TEXT.clone();
        this.background = true;
        this.paintable = this.GAUGE_PAINTABLE.clone().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
        this.inProgress = false;
        this.IN_GAME_PROCESSOR = ProgressCanvasAnonymous1::new(this as *const Self as *mut Self, crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>);
        this.inGameProcessor = Processor::getInstance();
        this.progressEndListener = crate::org::allbinary::graphics::canvas::transition::progress::ProgressEndListener::ProgressEndListener_instance.with(Clone::clone).clone();
        this.backgroundLabel = String::from("Background AI Game Loading...");
        this.START_BACKGROUND = String::from("startBackground");
        this.ADD_PORTION = String::from("addPortion");
        this.ADD_EARLY_PORTION = String::from("addEarlyPortion");
        // super(...) is in the struct literal above
        this.backgroundBasicColor = backgroundBasicColor.clone();
        this.gauge = { let java_value = (ABCustomGaugeItem::new({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, ((this.maxValue) as i32), 0, backgroundBasicColor.clone(), foregroundBasicColor.clone())).clone(); java_value };
    }

    pub fn new(mut title: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(title, backgroundBasicColor, foregroundBasicColor);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        { let java_receiver = self.gauge.clone(); let java_arguments = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()) + 2,); jcall!(java_receiver).setHeight(java_arguments.0); };
        self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
    }
    

    pub fn init(&mut self, mut gameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>>) {
        self.allbinaryMidlet = gameMidlet.clone();
    }
    

    // throws Exception
    pub fn update(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
    }
    

    pub fn getMaxValue(&mut self) -> f32 {
        return self.maxValue.clone();
    }
    

    pub fn start(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).START_METHOD_NAME.clone(); java_field }).clone());
        { let java_arguments = (true,); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(self.gauge).setHeight(30);
        jcall!(self.gauge).setLabel(({ let java_field = jcall!(self.commonStrings).PLEASE_WAIT.clone(); java_field }).clone());
        { let java_arguments = (self.TEXT.clone(),); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setText(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (0,); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.inGameProcessor = { let java_value = (Processor::getInstance()).clone(); java_value };
        self.paintable = self.GAUGE_PAINTABLE.clone().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
        self.inProgress = true;
    }
    

    pub fn startBackground(&mut self, mut background: bool) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.START_BACKGROUND.clone());
        { let java_arguments = (background.clone(),); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.myFontProcessor = self.updateMyFontProcessor.clone();
        jcall!(self.gauge).setLabel(self.backgroundLabel.clone());
        { let java_arguments = (self.TEXT.clone(),); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setText(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (0,); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.inGameProcessor = { let java_value = (Processor::getInstance()).clone(); java_value };
        self.paintable = self.GAUGE_PAINTABLE.clone().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
    }
    

    pub fn endActual(&mut self) {
        { let listener = (self.allbinaryMidlet).clone(); let args = (({ let java_field = jcall!(GameCommandsFactory::getInstance()).SHOW_GAME_CANVAS.clone(); java_field }).clone(), crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>)); crate::javax::microedition::lcdui::CommandListener::CommandListener::commandAction(&mut *jcall!(listener), args.0, args.1); };
        self.inProgress = false;
        { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::inGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn inGame(&mut self) {
        jcall!(self.progressEndListener).onEndEvent();
        self.inGameProcessor = self.IN_GAME_PROCESSOR.clone();
    }
    

    pub fn end(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).END_METHOD_NAME.clone(); java_field }).clone());
        { let java_receiver = self.gauge.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::getMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
        { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::endActual(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        self.paintable = { let java_value = (NullPaintable::getInstance()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
    }
    

    pub fn endFromInitialLazyLoadingComplete(&mut self) {
        jcall!(self.progressEndListener).onEndEvent();
        { let java_receiver = self.gauge.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::getMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
        self.inGameProcessor = self.IN_GAME_PROCESSOR.clone();
    }
    

    pub fn isInGame(&mut self) -> bool {
        if match (&self.inGameProcessor, &self.IN_GAME_PROCESSOR) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn endIfPaintedSinceStart(&mut self) {
    }
    

    pub fn addEarlyPortion(&mut self, mut value: i32, mut text: String, mut index: i32) {
        { let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(text.clone()).append({ let java_argument = ({ let receiver = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(index.clone()); receiver }).expect("NullPointerException").to_string(); java_argument }).toString(); java_argument },); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setText(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_receiver = self.gauge.clone(); let java_arguments = (({ let java_value = jcall!(self.gauge).getValue(); java_value }) + { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::getMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } / ((value) as f32),); jcall!(java_receiver).setValue(java_arguments.0); };
    }
    

    pub fn addPortion(&mut self, mut value: i32, mut text: String, mut index: i32) {
        { let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(text.clone()).append({ let java_argument = ({ let receiver = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(index.clone()); receiver }).expect("NullPointerException").to_string(); java_argument }).toString(); java_argument },); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setText(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        PreLogUtil::put(self.text.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.ADD_PORTION.clone());
        { let java_receiver = self.gauge.clone(); let java_arguments = (({ let java_value = jcall!(self.gauge).getValue(); java_value }) + { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::getMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } / ((value) as f32),); jcall!(java_receiver).setValue(java_arguments.0); };
    }
    

    pub fn addNormalPortion(&mut self, mut value: i32, mut text: String) {
        if self.text != text {
            PreLogUtil::put(text.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.ADD_PORTION.clone());
        }
        { let java_arguments = (text.clone(),); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::setText(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_receiver = self.gauge.clone(); let java_arguments = (({ let java_value = jcall!(self.gauge).getValue(); java_value }) + { let java_arguments = (); crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn::getMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } / ((value) as f32),); jcall!(java_receiver).setValue(java_arguments.0); };
    }
    

    pub fn setValue(&mut self, mut value: i32) {
        self.value = ((value) as f32);
        jcall!(self.gauge).setValue(((value) as f32));
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if matches!((&self.paintable,&self.GAUGE_PAINTABLE),(Some(current),Some(gauge)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(gauge))) { self.paint2(graphics.clone()); } else { jcall!(self.paintable).paint(graphics.clone()); } };
    }
    

    pub fn paint2(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { self.updateMeasurement(graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = graphics.clone(); let java_arguments = (jcall!(self.backgroundBasicColor).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
        { let java_receiver = graphics.clone(); let java_arguments = (0, 0, { let java_argument = jcall!(self.displayInfo).getLastWidth(); java_argument }, { let java_argument = jcall!(self.displayInfo).getLastHeight(); java_argument },); jcall!(java_receiver).fillRect(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
        jcall!(self.gauge).paintXY(graphics.clone(), 0, 0);
        self.hasPainted = true;
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn getValue(&mut self) -> f32 {
        return self.value.clone();
    }
    

    pub fn setText(&mut self, mut text: String) {
        self.text = text.clone();
    }
    

    pub fn getText(&mut self) -> String {
        return self.text.clone();
    }
    

    pub fn setBackground(&mut self, mut background: bool) {
        self.background = background.clone();
    }
    

    pub fn isBackground(&mut self) -> bool {
        return self.background.clone();
    }
    

    pub fn endActualOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>) {
        { let listener = (({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().allbinaryMidlet.clone(); java_field })).clone(); let args = (({ let java_field = jcall!(GameCommandsFactory::getInstance()).SHOW_GAME_CANVAS.clone(); java_field }).clone(), crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>)); crate::javax::microedition::lcdui::CommandListener::CommandListener::commandAction(&mut *jcall!(listener), args.0, args.1); };
        jcall!(sharedReceiver).as_ProgressCanvas_mut().inProgress = false;
        jcall!(sharedReceiver).inGame();
    }
    

    pub fn endOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().logUtil.clone(); java_field })).putF(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().commonStrings.clone(); java_field })).START.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().commonStrings.clone(); java_field })).END_METHOD_NAME.clone(); java_field }).clone());
        { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().gauge.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(sharedReceiver).getMaxValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
        crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endActualOnReference((sharedReceiver).clone());
        jcall!(sharedReceiver).as_ProgressCanvas_mut().paintable = NullPaintable::getInstance().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
    }
    

    pub fn endFromInitialLazyLoadingCompleteOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().progressEndListener.clone(); java_field })).onEndEvent();
        { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().gauge.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(sharedReceiver).getMaxValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
        jcall!(sharedReceiver).as_ProgressCanvas_mut().inGameProcessor = { let assigned = { let java_value = (({ let java_field = jcall!(sharedReceiver).as_ProgressCanvas_mut().IN_GAME_PROCESSOR.clone(); java_field })).clone(); java_value }.clone(); assigned };
    }
    

    pub fn endIfPaintedSinceStartOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ProgressCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ProgressCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ProgressCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ProgressCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ProgressCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: RunnableCanvas::default_struct(),
            hasPainted: false,
            backgroundBasicColor: None,
            GAUGE_PAINTABLE: None,
            maxValue: 0.0_f32,
            gauge: None,
            TEXT: String::new(),
            updateMyFontProcessor: None,
            myFontProcessor: None,
            allbinaryMidlet: None,
            value: 0.0_f32,
            text: String::new(),
            background: false,
            paintable: None,
            inProgress: false,
            IN_GAME_PROCESSOR: None,
            inGameProcessor: None,
            progressEndListener: None,
            backgroundLabel: String::new(),
            START_BACKGROUND: String::new(),
            ADD_PORTION: String::new(),
            ADD_EARLY_PORTION: String::new(),
        }
    }
}
impl std::ops::Deref for ProgressCanvas {
    type Target = RunnableCanvas;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ProgressCanvas {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait ProgressCanvasDyn: crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn + crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface + crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface {
    fn as_ProgressCanvas(&self) -> &ProgressCanvas;
    fn as_ProgressCanvas_mut(&mut self) -> &mut ProgressCanvas;
    fn init(&mut self, mut gameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>>) { ProgressCanvas::init(self.as_ProgressCanvas_mut(), gameMidlet) }
    fn update(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { ProgressCanvas::update(self.as_ProgressCanvas_mut(), graphics) }
    fn getMaxValue(&mut self) -> f32 { ProgressCanvas::getMaxValue(self.as_ProgressCanvas_mut()) }
    fn start(&mut self) { ProgressCanvas::start(self.as_ProgressCanvas_mut()) }
    fn startBackground(&mut self, mut background: bool) { ProgressCanvas::startBackground(self.as_ProgressCanvas_mut(), background) }
    fn endActual(&mut self) { ProgressCanvas::endActual(self.as_ProgressCanvas_mut()) }
    fn inGame(&mut self) { ProgressCanvas::inGame(self.as_ProgressCanvas_mut()) }
    fn end(&mut self) { ProgressCanvas::end(self.as_ProgressCanvas_mut()) }
    fn endFromInitialLazyLoadingComplete(&mut self) { ProgressCanvas::endFromInitialLazyLoadingComplete(self.as_ProgressCanvas_mut()) }
    fn isInGame(&mut self) -> bool { ProgressCanvas::isInGame(self.as_ProgressCanvas_mut()) }
    fn endIfPaintedSinceStart(&mut self) { ProgressCanvas::endIfPaintedSinceStart(self.as_ProgressCanvas_mut()) }
    fn addEarlyPortion(&mut self, mut value: i32, mut text: String, mut index: i32) { ProgressCanvas::addEarlyPortion(self.as_ProgressCanvas_mut(), value, text, index) }
    fn addPortion(&mut self, mut value: i32, mut text: String, mut index: i32) { ProgressCanvas::addPortion(self.as_ProgressCanvas_mut(), value, text, index) }
    fn addNormalPortion(&mut self, mut value: i32, mut text: String) { ProgressCanvas::addNormalPortion(self.as_ProgressCanvas_mut(), value, text) }
    fn setValue(&mut self, mut value: i32) { ProgressCanvas::setValue(self.as_ProgressCanvas_mut(), value) }
    fn paint2(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { ProgressCanvas::paint2(self.as_ProgressCanvas_mut(), graphics) }
    fn getValue(&mut self) -> f32 { ProgressCanvas::getValue(self.as_ProgressCanvas_mut()) }
    fn setText(&mut self, mut text: String) { ProgressCanvas::setText(self.as_ProgressCanvas_mut(), text) }
    fn getText(&mut self) -> String { ProgressCanvas::getText(self.as_ProgressCanvas_mut()) }
    fn setBackground(&mut self, mut background: bool) { ProgressCanvas::setBackground(self.as_ProgressCanvas_mut(), background) }
    fn isBackground(&mut self) -> bool { ProgressCanvas::isBackground(self.as_ProgressCanvas_mut()) }
}
impl ProgressCanvasDyn for ProgressCanvas {
    fn as_ProgressCanvas(&self) -> &ProgressCanvas { self }
    fn as_ProgressCanvas_mut(&mut self) -> &mut ProgressCanvas { self }
}

impl crate::javax::microedition::lcdui::Canvas::CanvasDyn for ProgressCanvas {
    fn as_Canvas(&self) -> &crate::javax::microedition::lcdui::Canvas::Canvas { &self.base.base.base }
    fn as_Canvas_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Canvas::Canvas { &mut self.base.base.base }
}
impl crate::javax::microedition::lcdui::Displayable::DisplayableDyn for ProgressCanvas {
    fn as_Displayable(&self) -> &crate::javax::microedition::lcdui::Displayable::Displayable { &self.base.base.base.base }
    fn as_Displayable_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Displayable::Displayable { &mut self.base.base.base.base }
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
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn repaint(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn repaint4(&mut self, p1: i32, p2: i32, p3: i32, p4: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint4(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1, p2, p3, p4) }
    fn sizeChanged2(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::sizeChanged2(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn showNotify(&mut self) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::showNotify(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self)) }
    fn setFullScreenMode(&mut self, p1: bool) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setFullScreenMode(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getTypeAsInt(&mut self) -> i32 { crate::javax::microedition::lcdui::Canvas::Canvas::getTypeAsInt(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
}
impl crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn for ProgressCanvas {
    fn as_RunnableCanvas(&self) -> &crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas { &self.base }
    fn as_RunnableCanvas_mut(&mut self) -> &mut crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas { &mut self.base }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
}
impl crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn for ProgressCanvas {
    fn as_MyCanvas(&self) -> &crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &self.base.base }
    fn as_MyCanvas_mut(&mut self) -> &mut crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &mut self.base.base }
}
impl crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface for ProgressCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface for ProgressCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeAllCommands(&mut self) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeAllCommands(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
}


pub struct ProgressCanvasAnonymous1 {
    pub base: Processor,
    pub pathFindingThreadPool: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ThreadPool::ThreadPoolDyn>>>,
    pub jouter: *mut ProgressCanvas,
    pub jouter_rc: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ProgressCanvasAnonymous1
impl crate::java::lang::JavaCycles::JavaTrace for ProgressCanvasAnonymous1 {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pathFindingThreadPool, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.jouter_rc, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pathFindingThreadPool);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.jouter_rc);
    }
}


impl ProgressCanvasAnonymous1 {

    pub fn new_struct(jouter: *mut ProgressCanvas, jouter_rc: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: Processor::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            pathFindingThreadPool: None,
        };
        this.pathFindingThreadPool = PathFindingThreadPool::getInstance();
        this
    }

    pub fn new(jouter: *mut ProgressCanvas, jouter_rc: Option<Rc<RefCell<dyn ProgressCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        // throws Exception
        pub fn process(&mut self) {
            jcall!(self.pathFindingThreadPool).runAPriorityTask();
        }
}
impl std::ops::Deref for ProgressCanvasAnonymous1 {
    type Target = Processor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ProgressCanvasAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::canvas::Processor::ProcessorDyn for ProgressCanvasAnonymous1 {
    fn as_Processor(&self) -> &crate::org::allbinary::canvas::Processor::Processor { &self.base }
    fn as_Processor_mut(&mut self) -> &mut crate::org::allbinary::canvas::Processor::Processor { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}


