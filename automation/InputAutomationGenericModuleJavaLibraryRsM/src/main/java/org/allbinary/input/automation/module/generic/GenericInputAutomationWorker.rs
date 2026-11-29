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
// package org.allbinary.input.automation.module.generic
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::util::HashMap::HashMap;
use crate::java::util::Set::Set;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker;
use crate::org::allbinary::input::automation::module::InputAutomationActionInterface::InputAutomationActionInterface;
use crate::org::allbinary::input::automation::module::generic::configuration::profile::GenericProfile::GenericProfile;
use crate::org::allbinary::input::automation::module::generic::configuration::profile::GenericProfileDataWorkerType::GenericProfileDataWorkerType;
use crate::org::allbinary::input::automation::module::generic::configuration::profile::actions::GenericProfileAction::GenericProfileAction;
use crate::org::allbinary::input::automation::module::generic::configuration::profile::actions::script::GenericProfileActionScript::GenericProfileActionScript;
use crate::org::allbinary::input::media::image::capture::CapturedBufferedImagesCacheSingleton::CapturedBufferedImagesCacheSingleton;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::util::cache::J2SECacheInterface::J2SECacheInterface;
use crate::org::allbinary::media::image::comparison::ImageComparatorConstraintsInterface::ImageComparatorConstraintsInterface;
use crate::org::allbinary::media::image::comparison::ImageComparisonWorker::ImageComparisonWorker;
use crate::org::allbinary::media::image::comparison::motion::MotionRectangleConstraintsInterface::MotionRectangleConstraintsInterface;
use crate::org::allbinary::media::image::comparison::motion::MotionRectanglesWorker::MotionRectanglesWorker;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct GenericInputAutomationWorker {
    pub base: AbstractInputAutomationWorker,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub PROCESS_DATA_WORKER_RESULTS: String,
    pub lastFrame: Option<i64>,
    pub frame: Option<i64>,
    pub genericProfile: Option<Rc<RefCell<GenericProfile>>>,
}

impl crate::org::allbinary::thread::RunnableInterface::RunnableInterface for GenericInputAutomationWorker {
    fn isRunning(&mut self) -> bool { crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker::isRunning(crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorkerDyn::as_AbstractInputAutomationWorker_mut(self)) }
    fn setRunning(&mut self, p1: bool) { crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker::setRunning(crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorkerDyn::as_AbstractInputAutomationWorker_mut(self), p1) }
    fn setThread(&mut self, p1: Option<Rc<RefCell<crate::java::lang::Thread::Thread>>>) { crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker::setThread(crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorkerDyn::as_AbstractInputAutomationWorker_mut(self), p1) }
}
impl crate::Runnable for GenericInputAutomationWorker {
    fn run(&mut self) { crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker::run(crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorkerDyn::as_AbstractInputAutomationWorker_mut(self)) }
}

impl GenericInputAutomationWorker {
    

    pub fn new_struct(mut inputAutomationActionInterface: Option<Rc<RefCell<dyn InputAutomationActionInterface>>>, mut genericProfile: Option<Rc<RefCell<GenericProfile>>>, mut motionRectangleConstraintsInterface: Option<Rc<RefCell<dyn MotionRectangleConstraintsInterface>>>, mut imageComparatorConstraintsInterface: Option<Rc<RefCell<dyn ImageComparatorConstraintsInterface>>>) -> Self {
        let mut this = Self {
            base: AbstractInputAutomationWorker::new_struct(inputAutomationActionInterface.clone()),
            logUtil: None,
            PROCESS_DATA_WORKER_RESULTS: String::new(),
            lastFrame: None,
            frame: None,
            genericProfile: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.PROCESS_DATA_WORKER_RESULTS = String::from("processDataWorkerResults");
        this.lastFrame = Some((-1) as i64);
        // super(...) is in the struct literal above
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        { let java_arguments = (GenericProfileCaptureWorkerFactory::GenericProfileCaptureWorkerFactory::getInstance(genericProfile.clone()),); this.setCaptureWorker(java_arguments.0) };
        this.setInputAutomationActionInterface(inputAutomationActionInterface.clone());
        this.setImageComparisonWorker(ImageComparisonWorker::new(imageComparatorConstraintsInterface.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::image::comparison::ImageComparisonWorker::ImageComparisonWorkerDyn>>));
        this.setMotionRectanglesWorker(MotionRectanglesWorker::new(motionRectangleConstraintsInterface.clone()));
        this.setGenericProfile(genericProfile.clone());
        let mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(this.getGenericProfile()).getGenericProfileDataWorkerTypeVector();
        let mut size: i32 = jcall!(vector).size();
        for index in (0..size) {
            let mut genericProfileDataWorkerType: Option<Rc<RefCell<dyn crate::org::allbinary::input::automation::module::generic::configuration::profile::GenericProfileDataWorkerType::GenericProfileDataWorkerTypeDyn>>> = { let java_object = (jcall!(vector).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::input::automation::module::generic::configuration::profile::GenericProfileDataWorkerType::GenericProfileDataWorkerTypeDyn>>>>().expect("ClassCastException").clone()) };
            jcall!(this.logUtil).putF(format!("{}{}", String::from("Adding Listener: "), { match (genericProfileDataWorkerType).clone() { Some(java_reference) => format!("{:p}", Rc::as_ptr(&java_reference)), None => String::from("null") } }), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            if match (&genericProfileDataWorkerType, &unsafe { crate::org::allbinary::input::automation::module::generic::configuration::profile::GenericProfileDataWorkerType::GenericProfileDataWorkerType_COMPARISON.clone() }) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(this.getCaptureWorker()).addListenerInterface(this.getImageComparisonWorker());
            } else if match (&genericProfileDataWorkerType, &unsafe { crate::org::allbinary::input::automation::module::generic::configuration::profile::GenericProfileDataWorkerType::GenericProfileDataWorkerType_MOTION.clone() }) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(this.getImageComparisonWorker()).as_ImageComparisonWorker_mut().addListenerInterface(this.getMotionRectanglesWorker().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            }
        }
        this
    }

    pub fn new(mut inputAutomationActionInterface: Option<Rc<RefCell<dyn InputAutomationActionInterface>>>, mut genericProfile: Option<Rc<RefCell<GenericProfile>>>, mut motionRectangleConstraintsInterface: Option<Rc<RefCell<dyn MotionRectangleConstraintsInterface>>>, mut imageComparatorConstraintsInterface: Option<Rc<RefCell<dyn ImageComparatorConstraintsInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(inputAutomationActionInterface, genericProfile, motionRectangleConstraintsInterface, imageComparatorConstraintsInterface))))
    }
    

    // throws Exception
    pub fn processDataWorkerResults(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_DATA_WORKER_RESULTS.clone());
        self.waitForDataWorkers();
        let mut cacheInterface: Option<Rc<RefCell<dyn J2SECacheInterface>>> = (|| -> Option<Rc<RefCell<dyn J2SECacheInterface>>> { panic!("ClassCastException: a Rust dyn CacheInterface cannot be cast to dyn J2SECacheInterface") })();
        let mut keyArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(jcall!(cacheInterface).keySet()).toArray();
        if (keyArray.len() as i32) > 0 {
            jcall!(self.logUtil).putF(String::from("Image Available"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_DATA_WORKER_RESULTS.clone());
            self.setFrame({ let java_object = (keyArray[((keyArray.len() as i32) - 1) as usize]).clone(); java_object.as_ref().map(|object| { let object = object.borrow(); object.downcast_ref::<i64>().copied().or_else(|| object.downcast_ref::<Option<i64>>().copied().flatten()).expect("ClassCastException") }) });
            if (self.getFrame()).unwrap() > (self.lastFrame).unwrap() {
                { let java_receiver = self.logUtil.clone(); let java_arguments = (format!("{}{}", String::from("Processing new frame: "), self.getFrame()), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_DATA_WORKER_RESULTS.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                let mut hashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = jcall!(jcall!(self.getGenericProfile()).getGenericProfileActions()).getHashMap();
                let mut set: Option<Rc<RefCell<dyn Set<crate::JavaObject>>>> = jcall!(hashMap).keySet();
                { let java_receiver = self.logUtil.clone(); let java_arguments = (format!("{}{}", format!("{}{}", String::from("Processing "), jcall!(set).size()), String::from("Actions")), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_DATA_WORKER_RESULTS.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                let mut actionNameArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(set).toArray();
                let mut size: i32 = (actionNameArray.len() as i32).clone();
                for index in (0..size) {
                    let mut actionNameString: String = { let java_object = (actionNameArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
                    jcall!(self.logUtil).putF(format!("{}{}", String::from("Processing Action: "), actionNameString), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_DATA_WORKER_RESULTS.clone());
                    let mut genericProfileAction: Option<Rc<RefCell<GenericProfileAction>>> = { let java_object = (jcall!(hashMap).get(crate::java_into_object(actionNameString.clone()))).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<GenericProfileAction>>>>().expect("ClassCastException").clone()) };
                    let mut genericProfileActionScript: Option<Rc<RefCell<GenericProfileActionScript>>> = jcall!(genericProfileAction).getGenericProfileActionScript();
                    let mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(genericProfileActionScript).getProfileActionConditionInterfaceVector();
                    CaptureWorkerUtil::CaptureWorkerUtil::processProfileActionConditions(vector.clone(), self.getFrame());
                }
                self.lastFrame = self.getFrame();
            }
        } else {
            jcall!(self.logUtil).putF(String::from("Image Not Available"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PROCESS_DATA_WORKER_RESULTS.clone());
        }
    }
    

    // throws Exception
    pub fn process(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).PROCESS.clone(); java_field }).clone());
        self.startDataWorkers();
        self.processDataWorkerResults();
    }
    

    pub fn getGenericProfile(&mut self) -> Option<Rc<RefCell<GenericProfile>>> {
        return self.genericProfile.clone();
    }
    

    pub fn setGenericProfile(&mut self, mut genericProfile: Option<Rc<RefCell<GenericProfile>>>) {
        self.genericProfile = genericProfile.clone();
    }
    

    pub fn getFrame(&mut self) -> Option<i64> {
        return self.frame.clone();
    }
    

    pub fn setFrame(&mut self, mut frame: Option<i64>) {
        self.frame = frame.clone();
    }
}
impl std::ops::Deref for GenericInputAutomationWorker {
    type Target = AbstractInputAutomationWorker;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GenericInputAutomationWorker {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorkerDyn for GenericInputAutomationWorker {
    fn as_AbstractInputAutomationWorker(&self) -> &crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker { &self.base }
    fn as_AbstractInputAutomationWorker_mut(&mut self) -> &mut crate::org::allbinary::input::automation::module::AbstractInputAutomationWorker::AbstractInputAutomationWorker { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}


