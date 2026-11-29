// Generated Code Do Not Modify
// package org.allbinary.media.audio.music
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::android::app::Service::Service;
use crate::android::content::Intent::Intent;
use crate::android::media::MediaPlayer::MediaPlayer;
use crate::android::os::IBinder::IBinder;
use crate::org::allbinary::android::NullAndroidCanvas::NullAndroidCanvas;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStateStrings::CommonStateStrings;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::thread::ARunnable::ARunnable;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::MusicStrings::MusicStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BaseMusicService {
    pub base: Service,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub commonStateStrings: Option<Rc<RefCell<CommonStateStrings>>>,
    pub ALREADY_PLAYING: String,
    pub WAITING_FOR_MUSIC_TO_END: String,
    pub player: Option<Rc<RefCell<MediaPlayer>>>,
    pub songId: i32,
    pub leftVolume: i32,
    pub rightVolume: i32,
}


impl BaseMusicService {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: Service::new_struct(),
            logUtil: None,
            commonStrings: None,
            commonStateStrings: None,
            ALREADY_PLAYING: String::new(),
            WAITING_FOR_MUSIC_TO_END: String::new(),
            player: None,
            songId: 0,
            leftVolume: 0,
            rightVolume: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.commonStateStrings = CommonStateStrings::getInstance();
        this.ALREADY_PLAYING = String::from("This is one song per music service");
        this.WAITING_FOR_MUSIC_TO_END = String::from("Waiting for music to end");
        this.player = crate::org::allbinary::android::NullAndroidCanvas::NullAndroidCanvas_NULL_MEDIA_PLAYER.with(Clone::clone).clone();
        this.songId = -1;
        this.leftVolume = -1;
        this.rightVolume = -1;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn onBind(&mut self, mut intent: Option<Rc<RefCell<Intent>>>) -> Option<Rc<RefCell<IBinder>>> {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).BIND.clone(); java_field }).clone());
        return None;
    }
    

    pub fn onCreate(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).CREATE.clone(); java_field }).clone());
    }
    

    pub fn onDestroy(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).DESTROY.clone(); java_field }).clone());
        if !match (&self.player, &crate::org::allbinary::android::NullAndroidCanvas::NullAndroidCanvas_NULL_MEDIA_PLAYER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).PAUSE.clone(); java_field }).clone());
            jcall!(self.player).stop();
            jcall!(self.player).reset();
            jcall!(self.player).release();
        }
    }
    

    pub fn pause(&mut self) {
        if !match (&self.player, &crate::org::allbinary::android::NullAndroidCanvas::NullAndroidCanvas_NULL_MEDIA_PLAYER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).PAUSE.clone(); java_field }).clone());
            jcall!(self.player).pause();
        }
    }
    

    pub fn resume(&mut self) {
        if !match (&self.player, &crate::org::allbinary::android::NullAndroidCanvas::NullAndroidCanvas_NULL_MEDIA_PLAYER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !jcall!(self.player).isPlaying() {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).RESUME.clone(); java_field }).clone());
            jcall!(self.player).start();
        }
    }
    

    pub fn start(&mut self) {
        self.player = { let java_value = (MediaPlayer::create(None /* Java this: a &mut self method has no Rc of itself */, self.songId.clone())).clone(); java_value };
        jcall!(self.player).setVolume((((self.leftVolume) as f32)) / 100.0_f32, (((self.rightVolume) as f32)) / 100.0_f32);
        jcall!(self.player).setLooping(false);
        jcall!(self.player).start();
    }
    

    pub fn onStart(&mut self, mut intent: Option<Rc<RefCell<Intent>>>, mut startid: i32) {
        self.onStartCommandIntent(intent.clone());
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).START.clone(); java_field }).clone());
    }
    

    pub fn onStartCommand(&mut self, mut intent: Option<Rc<RefCell<Intent>>>, mut flags: i32, mut startId: i32) -> i32 {
        self.onStartCommandIntent(intent.clone());
        return unsafe { crate::android::app::Service::Service_START_STICKY.clone() }.clone();
    }
    

    pub fn onStartCommandIntent(&mut self, mut intent: Option<Rc<RefCell<Intent>>>) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).ON_START_COMMAND.clone(); java_field }).clone());
        let mut musicStrings: Option<Rc<RefCell<MusicStrings>>> = MusicStrings::getInstance();
        if intent.is_some() {
            let mut command: i32 = jcall!(intent).getIntExtra(({ let java_field = jcall!(self.commonStateStrings).ON_START_COMMAND.clone(); java_field }).clone(), -1);
            { let java_receiver = self.logUtil.clone(); let java_arguments = (format!("{}{}", ({ let java_field = jcall!(CommonLabels::getInstance()).COMMAND_LABEL.clone(); java_field }), command), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).ON_START_COMMAND.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if command == 1 {
                self.pause();
                return;
            } else if command == 2 {
                self.resume();
                return;
            } else {
                self.songId = { let java_value = (jcall!(intent).getIntExtra(({ let java_field = jcall!(musicStrings).SONG_EXTRA.clone(); java_field }).clone(), -1)).clone(); java_value };
                self.leftVolume = { let java_value = (jcall!(intent).getIntExtra(({ let java_field = jcall!(musicStrings).LEFT_VOLUME.clone(); java_field }).clone(), -1)).clone(); java_value };
                self.rightVolume = { let java_value = (jcall!(intent).getIntExtra(({ let java_field = jcall!(musicStrings).RIGHT_VOLUME.clone(); java_field }).clone(), -1)).clone(); java_value };
            }
        } else {
            panic!("{:?}", format!("{}: {:?}", "RuntimeException", (String::from("Started service without intent"))));
        }
        if self.songId != -1 {
            ();
            if !match (&self.player, &crate::org::allbinary::android::NullAndroidCanvas::NullAndroidCanvas_NULL_MEDIA_PLAYER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && jcall!(self.player).isPlaying() {
                let mut player: Option<Rc<RefCell<MediaPlayer>>> = self.player.clone();
                jcall!(self.logUtil).putF(self.ALREADY_PLAYING.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStateStrings).ON_START_COMMAND.clone(); java_field }).clone());
                let mut runnable: Option<Rc<RefCell<dyn Runnable>>> = MusicRunnable::new(None /* Java this: a &mut self method has no Rc of itself */, player.clone(), intent.clone()).map(|reference| reference as Rc<RefCell<dyn Runnable>>).map(|reference| reference as Rc<RefCell<dyn Runnable>>);
                let mut thread: Option<Rc<RefCell<Thread>>> = Thread::new1(runnable.clone());
                jcall!(thread).start();
                return;
            }
            self.start();
        }
    }
}
impl std::ops::Deref for BaseMusicService {
    type Target = Service;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BaseMusicService {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BaseMusicServiceDyn: std::any::Any {
    fn as_BaseMusicService(&self) -> &BaseMusicService;
    fn as_BaseMusicService_mut(&mut self) -> &mut BaseMusicService;
    fn onBind(&mut self, mut intent: Option<Rc<RefCell<Intent>>>) -> Option<Rc<RefCell<IBinder>>> { BaseMusicService::onBind(self.as_BaseMusicService_mut(), intent) }
    fn onCreate(&mut self) { BaseMusicService::onCreate(self.as_BaseMusicService_mut()) }
    fn onDestroy(&mut self) { BaseMusicService::onDestroy(self.as_BaseMusicService_mut()) }
    fn pause(&mut self) { BaseMusicService::pause(self.as_BaseMusicService_mut()) }
    fn resume(&mut self) { BaseMusicService::resume(self.as_BaseMusicService_mut()) }
    fn start(&mut self) { BaseMusicService::start(self.as_BaseMusicService_mut()) }
    fn onStart(&mut self, mut intent: Option<Rc<RefCell<Intent>>>, mut startid: i32) { BaseMusicService::onStart(self.as_BaseMusicService_mut(), intent, startid) }
    fn onStartCommand(&mut self, mut intent: Option<Rc<RefCell<Intent>>>, mut flags: i32, mut startId: i32) -> i32 { BaseMusicService::onStartCommand(self.as_BaseMusicService_mut(), intent, flags, startId) }
    fn onStartCommandIntent(&mut self, mut intent: Option<Rc<RefCell<Intent>>>) { BaseMusicService::onStartCommandIntent(self.as_BaseMusicService_mut(), intent) }
}
impl BaseMusicServiceDyn for BaseMusicService {
    fn as_BaseMusicService(&self) -> &BaseMusicService { self }
    fn as_BaseMusicService_mut(&mut self) -> &mut BaseMusicService { self }
}



//A member class instead of a local class using the method's player and intent since most of the converted languages do not have local classes.
pub struct MusicRunnable {
    pub base: ARunnable,
    pub baseMusicService: Option<Rc<RefCell<dyn BaseMusicServiceDyn>>>,
    pub player: Option<Rc<RefCell<MediaPlayer>>>,
    pub intent: Option<Rc<RefCell<Intent>>>,
}


impl MusicRunnable {
        

        pub fn new_struct(mut baseMusicService: Option<Rc<RefCell<dyn BaseMusicServiceDyn>>>, mut player: Option<Rc<RefCell<MediaPlayer>>>, mut intent: Option<Rc<RefCell<Intent>>>) -> Self {
            let mut this = Self {
            base: ARunnable::new_struct(),
            baseMusicService: None,
            player: None,
            intent: None,
            };
            this.baseMusicService = baseMusicService.clone();
            this.player = player.clone();
            this.intent = intent.clone();
            this
        }

        pub fn new(mut baseMusicService: Option<Rc<RefCell<dyn BaseMusicServiceDyn>>>, mut player: Option<Rc<RefCell<MediaPlayer>>>, mut intent: Option<Rc<RefCell<Intent>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(baseMusicService, player, intent))))
        }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            let mut commonStateStrings: Option<Rc<RefCell<CommonStateStrings>>> = CommonStateStrings::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                while jcall!(self.player).isPlaying() {
                    jcall!(logUtil).putF(({ let java_field = jcall!(self.baseMusicService).as_BaseMusicService_mut().WAITING_FOR_MUSIC_TO_END.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStateStrings).ON_START_COMMAND.clone(); java_field }).clone());
                    std::thread::sleep(std::time::Duration::from_millis((1200) as u64));
                }
                jcall!(self.baseMusicService).onStartCommandIntent(self.intent.clone());
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStateStrings).ON_START_COMMAND.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for MusicRunnable {
    type Target = ARunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MusicRunnable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::thread::ARunnable::ARunnableDyn for MusicRunnable {
    fn as_ARunnable(&self) -> &crate::org::allbinary::thread::ARunnable::ARunnable { &self.base }
    fn as_ARunnable_mut(&mut self) -> &mut crate::org::allbinary::thread::ARunnable::ARunnable { &mut self.base }
}
impl crate::Runnable for MusicRunnable {
    fn run(&mut self) { Self::run(self) }
}


