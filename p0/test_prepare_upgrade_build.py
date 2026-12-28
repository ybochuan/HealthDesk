"""Focused host-only tests; never execute, install, resign or produce an APK."""
import hashlib, pathlib, tempfile, unittest, os, zipfile, subprocess
import prepare_upgrade_build as p

def source(role):
    # Host-only source fixtures: normally read the exact pinned local Git object;
    # an explicit fixture dir can provide verbatim connector-fetched texts in a no-checkout cloud.
    fixture=os.environ.get('HD_M8_TEST_FROZEN_SOURCE_DIR')
    if fixture:return (pathlib.Path(fixture)/f'{role}-frozen-app.gradle').read_bytes()
    return subprocess.check_output(['git','show',p.SPECS[role]['commit']+':'+p.GRADLE],
                                   cwd=pathlib.Path(__file__).resolve().parents[1])

class PreparationTests(unittest.TestCase):
    def test_real_source_overlay_old(self):
        raw=source('old')
        self.assertEqual(p.blob(raw),p.SPECS['old']['gradle'])
        out=p.overlay(raw,p.SPECS['old'])
        self.assertTrue(out.startswith(raw))
        self.assertIn(b"versionCode 3",out)
        self.assertEqual(out[len(raw):],p.OVERLAY)
    def test_real_source_overlay_new_only_two_version_lines(self):
        raw=source('new')
        self.assertEqual(p.blob(raw),p.SPECS['new']['gradle'])
        out=p.overlay(raw,p.SPECS['new'])
        self.assertEqual(out[:-len(p.OVERLAY)],raw.replace(b'        versionCode 3\n',b'        versionCode 4\n').replace(b"        versionName '0.3-m2'\n",b"        versionName '0.4-m8-synthetic'\n"))
        self.assertIn(b"applicationId 'org.healthdesk.preview'",out)
    def test_changed_source_or_wrong_role_refused(self):
        for raw,spec in [(source('new')+b'\n',p.SPECS['new']),(source('old'),p.SPECS['new'])]:
            with self.subTest(),self.assertRaisesRegex(p.Rejected,'SOURCE_GRADLE_BLOB'):
                p.overlay(raw,spec)
    def test_task_and_signing_boundary(self):
        out=p.OVERLAY.decode()
        self.assertIn("gradle.startParameter.taskNames != [':app:assembleDebug']",out)
        self.assertIn('buildTypes.debug.signingConfig',out)
        self.assertNotIn('buildTypes.release',out)
        self.assertIn("System.getenv('HD_M8_SYNTHETIC_KEYSTORE')",out)
        self.assertIn("System.getenv('HD_M8_SYNTHETIC_PASSWORD')",out)
        self.assertNotIn('storePassword \'android\'',out)
    def test_env_strips_project_and_injected_jvm_flags(self):
        root=pathlib.Path('/tmp/hd-synthetic-root')
        inherited={'PATH':'/bin','ORG_GRADLE_PROJECT_m5Hc':'true','GRADLE_OPTS':'evil','JAVA_TOOL_OPTIONS':'evil','JDK_JAVA_OPTIONS':'evil','ANDROID_SERIAL':'phone','GRADLE_USER_HOME':'personal','HOME':'personal'}
        env=p.isolated_env(root,pathlib.Path('/sdk'),pathlib.Path('/jdk'),inherited)
        self.assertEqual(env['GRADLE_USER_HOME'],str(root/'gradle-user'))
        self.assertEqual(env['ANDROID_USER_HOME'],str(root/'android-user'))
        for n in ('ORG_GRADLE_PROJECT_m5Hc','GRADLE_OPTS','JAVA_TOOL_OPTIONS','JDK_JAVA_OPTIONS','ANDROID_SERIAL'):
            self.assertNotIn(n,env)
    def test_owned_root_never_reuses_existing_directory(self):
        with tempfile.TemporaryDirectory() as td:
            root=pathlib.Path(td)
            with self.assertRaisesRegex(p.Rejected,'SCRATCH_MUST_BE_NEW'):p.new_root(root)
            fresh=root/'fresh';p.new_root(fresh);self.assertTrue(fresh.is_dir())
    def test_unsigned_archive_untrusted_digest_refused(self):
        with tempfile.TemporaryDirectory() as td:
            path=pathlib.Path(td)/'gradle.zip'
            with zipfile.ZipFile(path,'w') as z:z.writestr('gradle-8.11.1/lib/gradle-launcher-8.11.1.jar','not official')
            with self.assertRaisesRegex(p.Rejected,'GRADLE_DIST_SHA256'):p.unpack_gradle(path,pathlib.Path(td)/'scratch')
    def test_cache_copy_skips_locks_and_rejects_symlink(self):
        with tempfile.TemporaryDirectory(dir=pathlib.Path(__file__).resolve().parents[1]) as td:
            top=pathlib.Path(td);src=top/'modules-2';src.mkdir();(src/'files-2.1').mkdir();(src/'metadata-2.107').mkdir();(src/'files-2.1/data').write_bytes(b'abc');(src/'modules-2.lock').write_text('lock');(src/'gc.properties').write_text('read')
            dst=top/'dest';p.copy_cache(src,dst)
            self.assertEqual((dst/'files-2.1/data').read_bytes(),b'abc');self.assertFalse((dst/'modules-2.lock').exists());self.assertFalse((dst/'gc.properties').exists())
            if os.name != 'nt':
                (src/'bad').symlink_to(src/'files-2.1',target_is_directory=True)
                with self.assertRaisesRegex(p.Rejected,'CACHE_SYMLINK'):p.copy_cache(src,top/'dest2')
    def test_missing_real_sdk_rejects_without_creating_scratch(self):
        with tempfile.TemporaryDirectory() as td:
            root=pathlib.Path(td)
            with self.assertRaisesRegex(p.Rejected,'SDK_TOOL_OR_FILE_MISSING'):
                p.tool_files(root/'missing-sdk',root/'missing-jdk')
            self.assertEqual(list(root.iterdir()),[])
    def test_actual_local_git_overlay_isolated_and_detects_extra_path(self):
        with tempfile.TemporaryDirectory() as td:
            root=pathlib.Path(td);home=root/'home';home.mkdir();(home/'empty-hooks').mkdir()
            env=p.isolated_env(root,root/'sdk',root/'jdk')
            repo=root/'repo';repo.mkdir();p.git(repo,env,'init','--quiet')
            f=repo/p.GRADLE;f.parent.mkdir(parents=True);f.write_bytes(source('old'))
            (repo/'preserved.txt').write_text('fixture only')
            p.git(repo,env,'add','--','.');p.git(repo,env,'commit','--quiet','-m','synthetic fixture root')
            commit=p.git(repo,env,'rev-parse','HEAD')
            spec={**p.SPECS['old'],'commit':commit}
            clone=root/'clone';clone.mkdir();p.git(clone,env,'init','--quiet')
            p.git(clone,env,'-c','protocol.file.allow=always','fetch','--no-tags','--no-recurse-submodules',str(repo),commit)
            p.git(clone,env,'checkout','--detach',commit)
            expected=p.overlay((clone/p.GRADLE).read_bytes(),spec)
            (clone/p.GRADLE).write_bytes(expected)
            p.git(clone,env,'add','--',p.GRADLE);p.git(clone,env,'commit','--quiet','-m','synthetic only')
            self.assertEqual(p.check_overlay_commit(clone,env,spec,expected)[0],p.git(clone,env,'rev-parse','HEAD'))
            self.assertEqual(p.git(repo,env,'rev-parse','HEAD'),commit)
            self.assertEqual((repo/p.GRADLE).read_bytes(),source('old'))
            (clone/'preserved.txt').write_text('unexpected mutation')
            with self.assertRaisesRegex(p.Rejected,'SOURCE_NOT_CLEAN'):
                p.check_overlay_commit(clone,env,spec,expected)
    def test_fixed_command_never_runs_test_release_or_install(self):
        args=p.build_args(pathlib.Path('/jdk/bin/java'),pathlib.Path('/gradle/launcher.jar'),pathlib.Path('/isolated/home'))
        self.assertEqual(args[-1],':app:assembleDebug')
        self.assertIn('--offline',args);self.assertEqual(args[args.index('--dependency-verification')+1],'strict')
        self.assertEqual([a for a in args if a.startswith('-P')],['-Pkotlin.compiler.execution.strategy=in-process'])
        self.assertFalse(any(x in ' '.join(args) for x in ('assembleRelease','installDebug','connectedAndroidTest','--write-locks','--write-verification-metadata')))
if __name__=='__main__':unittest.main()

